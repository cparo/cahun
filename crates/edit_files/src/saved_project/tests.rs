use std::error::Error;
use std::io::ErrorKind;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use editor_core::snapshot::LocalTime;
use test_files::folder::TemporaryFolder;

use super::*;
use crate::project::tests::{project, write};
use crate::state::tests::changed;

/// The result of most tests.
pub type Outcome = Result<(), Box<dyn Error>>;

/// A stage of saving that can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Create,
    Copy,
    Open,
    Write,
    Flush,
    Rename,
}

/// What another program does to a file.
type Interference = Box<dyn Fn() + Send + Sync>;

/// The real disk, with faults.
#[derive(Default)]
pub struct FaultyDisk {
    /// Which stage fails, after doing half of what it should.
    fault: Option<Stage>,
    /// What another program does during this stage.
    interference: Option<(Stage, Interference)>,
    /// How many bytes were written.
    written: Mutex<usize>,
}

impl fmt::Debug for FaultyDisk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FaultyDisk({:?})", self.fault)
    }
}

impl FaultyDisk {
    /// A disk on which this stage fails.
    pub fn failing_at(stage: Stage) -> Arc<Self> {
        Arc::new(Self {
            fault: Some(stage),
            ..Self::default()
        })
    }

    /// A disk on which another program does this during this stage.
    pub fn with(stage: Stage, interference: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            interference: Some((stage, Box::new(interference))),
            ..Self::default()
        })
    }

    fn reach(&self, stage: Stage) -> std::io::Result<()> {
        if let Some((at, interfere)) = &self.interference
            && *at == stage
        {
            interfere();
        }
        if self.fault == Some(stage) {
            return Err(ErrorKind::StorageFull.into());
        }
        Ok(())
    }
}

impl Disk for FaultyDisk {
    fn create(&self, path: &Path) -> std::io::Result<File> {
        self.reach(Stage::Create)?;
        SystemDisk.create(path)
    }

    fn copy(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        if let Err(error) = self.reach(Stage::Copy) {
            let content = std::fs::read(from)?;
            std::fs::write(to, &content[..content.len() / 2])?;
            return Err(error);
        }
        SystemDisk.copy(from, to)
    }

    fn open(&self, path: &Path) -> std::io::Result<File> {
        self.reach(Stage::Open)?;
        SystemDisk.open(path)
    }

    fn write(&self, file: &mut File, bytes: &[u8]) -> std::io::Result<()> {
        if let Err(error) = self.reach(Stage::Write) {
            SystemDisk.write(file, &bytes[..bytes.len() / 2])?;
            return Err(error);
        }
        if let Ok(mut written) = self.written.lock() {
            *written += bytes.len();
        }
        SystemDisk.write(file, bytes)
    }

    fn flush(&self, file: &File) -> std::io::Result<()> {
        self.reach(Stage::Flush)?;
        SystemDisk.flush(file)
    }

    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.reach(Stage::Rename)?;
        SystemDisk.rename(from, to)
    }
}

/// The names of everything in a folder.
pub fn names(folder: &TemporaryFolder) -> std::io::Result<Vec<String>> {
    let entries = std::fs::read_dir(folder.path())?;
    let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
    let mut names = names.collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

/// Opens a project without faults.
fn open(path: &Path) -> Result<SavedProject, ProjectError> {
    open_on(Arc::new(SystemDisk), path)
}

fn open_on(disk: Arc<dyn Disk>, path: &Path) -> Result<SavedProject, ProjectError> {
    let (project, faults) = SavedProject::open_on(disk, path, &KNOWN)?;
    assert_eq!(faults, None);
    Ok(project)
}

/// A folder with the made-up project, its place and its content. Its state is not the starting one.
fn saved() -> Result<(TemporaryFolder, PathBuf, Vec<u8>), Box<dyn Error>> {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("photo.cahun");
    let content = write(&project()?)?;
    std::fs::write(&path, &content)?;
    Ok((folder, path, content))
}

/// What the whole file of the made-up project with this state holds.
fn whole(state: &State) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(write(&Project {
        state: state.clone(),
        ..project()?
    })?)
}

impl SavedProject {
    /// Saves the project with this state, and the snapshots that it has.
    fn save_state(&mut self, state: &State, may_replace: bool) -> Result<(), SaveError> {
        let snapshots = self.project.snapshots.clone();
        self.save(state, &snapshots, may_replace)
    }
}

/// Says that any file may be replaced.
const ANY: Existing<'_> = Existing::ReplaceIf(&|| true);

/// Sets when the content of this file last changed.
fn set_time(path: &Path, time: SystemTime) -> std::io::Result<()> {
    File::options().write(true).open(path)?.set_modified(time)
}

#[test]
fn test_save_gives_the_same_file_as_writing_the_whole() -> Outcome {
    let (folder, path, old) = saved()?;
    let mut saved = open(&path)?;
    let mut longer = changed()?;
    longer.chain.edits.extend(changed()?.chain.edits);
    let starting = State::starting(1.72);
    for state in [&starting, &longer, &State::default(), &longer, &longer] {
        saved.save_state(state, false)?;
        assert!(std::fs::read(&path)? == whole(state)?);
        assert!(saved.project().state == *state);
    }
    assert!(whole(&longer)? != old);
    assert_eq!(names(&folder)?, ["photo.cahun"]);
    Ok(())
}

#[test]
fn test_save_writes_only_from_the_first_change_on() -> Outcome {
    let (_folder, path, old) = saved()?;
    let disk = Arc::new(FaultyDisk::default());
    let mut saved = open_on(disk.clone(), &path)?;
    let starting = State::starting(0.72);
    saved.save_state(&starting, false)?;
    let new = whole(&starting)?;
    let state = b"edits.toml";
    let at = new.windows(state.len()).position(|bytes| bytes == state);
    let written = disk.written.lock().map_err(|_| "a panic elsewhere")?;
    assert!(*written > 0 && *written <= new.len() - at.ok_or("no state")?);
    assert!(new.len() < old.len());
    Ok(())
}

#[test]
fn test_save_that_fails_leaves_the_old_project_and_nothing_else() -> Outcome {
    for stage in [
        Stage::Copy,
        Stage::Open,
        Stage::Write,
        Stage::Flush,
        Stage::Rename,
    ] {
        let (folder, path, old) = saved()?;
        let mut saved = open_on(FaultyDisk::failing_at(stage), &path)?;
        for state in [State::default(), State::starting(1.72)] {
            let result = saved.save_state(&state, false);
            assert!(
                matches!(&result, Err(SaveError::Failed(ProjectError::Write(_)))),
                "{stage:?}: {result:?}"
            );
            assert!(std::fs::read(&path)? == old, "{stage:?}");
            assert_eq!(names(&folder)?, ["photo.cahun"], "{stage:?}");
        }
        // Once the fault is gone, saving goes on.
        saved.disk = Arc::new(SystemDisk);
        saved.save_state(&State::default(), false)?;
        assert!(std::fs::read(&path)? == whole(&State::default())?);
    }
    Ok(())
}

#[test]
fn test_save_leaves_a_read_only_project_alone() -> Outcome {
    let (folder, path, old) = saved()?;
    let mut saved = open(&path)?;
    let writable = std::fs::metadata(&path)?.permissions();
    let mut locked = writable.clone();
    locked.set_readonly(true);
    std::fs::set_permissions(&path, locked)?;
    // An administrator, which some test machines run as, may write it all the same.
    let is_refused = File::options().write(true).open(&path).is_err();
    let result = saved.save_state(&State::default(), false);
    std::fs::set_permissions(&path, writable)?;
    if is_refused {
        assert!(matches!(result, Err(SaveError::Failed(_))), "{result:?}");
        assert!(std::fs::read(&path)? == old);
    }
    assert_eq!(names(&folder)?, ["photo.cahun"]);
    Ok(())
}

#[test]
fn test_save_asks_before_replacing_a_changed_project() -> Outcome {
    let (folder, path, _) = saved()?;
    let mut saved = open(&path)?;
    let mut other = open(&path)?;
    other.save_state(&State::starting(0.72), false)?;
    let theirs = std::fs::read(&path)?;
    let result = saved.save_state(&State::default(), false);
    assert!(matches!(result, Err(SaveError::Changed)), "{result:?}");
    assert!(std::fs::read(&path)? == theirs);
    saved.save_state(&State::default(), true)?;
    assert!(std::fs::read(&path)? == whole(&State::default())?);
    saved.save_state(&State::starting(1.72), false)?;

    // Another file altogether, and a change in the middle that keeps the length.
    let whole_file = whole(&State::starting(1.72))?;
    let mut damaged = whole_file.clone();
    damaged[1000] ^= 1;
    for content in [b"mine".to_vec(), damaged] {
        std::fs::write(&path, &content)?;
        // Later than any rounding hides.
        set_time(&path, SystemTime::now() + Duration::from_secs(10))?;
        let result = saved.save_state(&State::default(), false);
        assert!(matches!(result, Err(SaveError::Changed)), "{result:?}");
        assert!(std::fs::read(&path)? == content);
        saved.save_state(&State::starting(1.72), true)?;
        assert!(std::fs::read(&path)? == whole_file);
    }
    assert_eq!(names(&folder)?, ["photo.cahun"]);
    Ok(())
}

#[test]
fn test_save_goes_on_after_a_project_was_only_touched() -> Outcome {
    let (_folder, path, _) = saved()?;
    let mut saved = open(&path)?;
    set_time(&path, SystemTime::now() - Duration::from_secs(1000))?;
    saved.save_state(&State::default(), false)?;
    assert!(std::fs::read(&path)? == whole(&State::default())?);
    Ok(())
}

#[test]
fn test_save_asks_before_creating_a_removed_project_again() -> Outcome {
    let (folder, path, _) = saved()?;
    let mut saved = open(&path)?;
    std::fs::remove_file(&path)?;
    let result = saved.save_state(&State::default(), false);
    assert!(matches!(result, Err(SaveError::Gone)), "{result:?}");
    assert!(names(&folder)?.is_empty());
    for stage in [Stage::Create, Stage::Write, Stage::Flush, Stage::Rename] {
        saved.disk = FaultyDisk::failing_at(stage);
        let result = saved.save_state(&State::default(), true);
        assert!(matches!(result, Err(SaveError::Failed(_))), "{stage:?}");
        assert!(names(&folder)?.is_empty(), "{stage:?}");
    }
    saved.disk = Arc::new(SystemDisk);
    saved.save_state(&State::default(), true)?;
    assert!(std::fs::read(&path)? == whole(&State::default())?);
    saved.save_state(&State::starting(0.72), false)?;
    Ok(())
}

#[test]
fn test_save_notices_a_change_made_while_it_runs() -> Outcome {
    for stage in [Stage::Copy, Stage::Write, Stage::Flush] {
        for may_replace in [false, true] {
            let (folder, path, _) = saved()?;
            let place = path.clone();
            let disk = FaultyDisk::with(stage, move || {
                let _ = std::fs::write(&place, "theirs");
            });
            let mut saved = open_on(disk, &path)?;
            let result = saved.save_state(&State::default(), may_replace);
            assert!(matches!(result, Err(SaveError::Changed)), "{result:?}");
            assert!(std::fs::read(&path)? == b"theirs");
            assert_eq!(names(&folder)?, ["photo.cahun"]);
        }
        let (folder, path, _) = saved()?;
        let place = path.clone();
        let disk = FaultyDisk::with(stage, move || {
            let _ = std::fs::remove_file(&place);
        });
        let mut saved = open_on(disk, &path)?;
        assert!(saved.save_state(&State::default(), false).is_err());
        assert!(names(&folder)?.is_empty());
    }
    Ok(())
}

#[test]
fn test_save_through_a_link_replaces_its_target() -> Outcome {
    let (folder, path, _) = saved()?;
    let elsewhere = TemporaryFolder::new()?;
    let link = elsewhere.path().join("link.cahun");
    // The standard library makes links in another way on each system.
    let _ = Command::new("ln").arg("-s").args([&path, &link]).status();
    if !std::fs::symlink_metadata(&link).is_ok_and(|link| link.is_symlink()) {
        eprintln!("skipped: no link could be made here");
        return Ok(());
    }
    let mut saved = open(&link)?;
    assert_eq!(saved.path(), link);
    for state in [State::default(), State::starting(1.72)] {
        saved.save_state(&state, false)?;
        assert!(std::fs::symlink_metadata(&link)?.is_symlink());
        assert!(!std::fs::symlink_metadata(&path)?.is_symlink());
        assert!(std::fs::read(&path)? == whole(&state)?);
    }
    assert_eq!(names(&folder)?, ["photo.cahun"]);
    assert_eq!(names(&elsewhere)?, ["link.cahun"]);

    // A link that is chosen as the place of a new project is replaced itself.
    let other = SavedProject::create_at(&link, project()?, ANY)?;
    assert!(!std::fs::symlink_metadata(&link)?.is_symlink());
    assert!(std::fs::read(&path)? == whole(&State::starting(1.72))?);
    assert!(std::fs::read(&link)? == write(other.project())?);
    Ok(())
}

/// The Finder tags of a file.
fn tags(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut command = Command::new("xattr");
    command.args(["-px", "com.apple.metadata:_kMDItemUserTags"]);
    Ok(command.arg(path).output()?.stdout)
}

#[test]
fn test_save_on_apfs_keeps_permissions_tags_and_creation_date() -> Outcome {
    let (folder, path, _) = saved()?;
    let run = |program: &str, arguments: &[&str], paths: &[&Path]| {
        let mut command = Command::new(program);
        let output = command.args(arguments).args(paths).output();
        output.is_ok_and(|output| output.status.success())
    };
    let tag = "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
        \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\"><plist version=\"1.0\"><array>\
        <string>Red\n6</string></array></plist>";
    let set_tag = ["-w", "com.apple.metadata:_kMDItemUserTags", tag];
    let clone = folder.path().join("clone");
    // Only macOS has both commands, and the second needs a disk that makes instant copies, as APFS does.
    if !run("xattr", &set_tag, &[&path]) || !run("cp", &["-c"], &[&path, &clone]) {
        eprintln!("skipped: this is not a Mac with APFS");
        return Ok(());
    }
    std::fs::remove_file(&clone)?;
    assert!(run("chmod", &["640"], &[&path]));
    let before = std::fs::metadata(&path)?;
    let tags_before = tags(&path)?;
    assert!(!tags_before.is_empty());
    // So that a file made now has another date.
    std::thread::sleep(Duration::from_millis(20));
    let mut saved = open(&path)?;
    for state in [State::default(), State::starting(1.72)] {
        saved.save_state(&state, false)?;
        let after = std::fs::metadata(&path)?;
        assert_eq!(after.permissions(), before.permissions());
        assert_eq!(after.created()?, before.created()?);
        assert_eq!(tags(&path)?, tags_before);
    }
    Ok(())
}

#[test]
fn test_open_writes_nothing() -> Outcome {
    let (folder, path, old) = saved()?;
    let time = std::fs::metadata(&path)?.modified()?;
    let opened = open(&path)?;
    assert_eq!(opened.project().state, project()?.state);
    drop(opened);
    assert!(std::fs::read(&path)? == old);
    assert_eq!(std::fs::metadata(&path)?.modified()?, time);
    assert_eq!(names(&folder)?, ["photo.cahun"]);
    Ok(())
}

#[test]
fn test_create_beside_takes_the_next_free_name() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let raw = folder.path().join("DSCF0001.RAF");
    std::fs::write(&raw, "raw")?;
    let expected = ["DSCF0001.cahun", "DSCF0001-2.cahun", "DSCF0001-3.cahun"];
    for name in expected {
        let mut new = SavedProject::create_beside(&raw, project()?)?;
        assert_eq!(new.path(), folder.path().join(name));
        assert!(std::fs::read(new.path())? == write(&project()?)?);
        new.save_state(&State::default(), false)?;
    }
    // What has the name does not matter.
    std::fs::create_dir(folder.path().join("DSCF0001-4.cahun"))?;
    let new = SavedProject::create_beside(&raw, project()?)?;
    assert_eq!(new.path(), folder.path().join("DSCF0001-5.cahun"));
    assert_eq!(std::fs::read(&raw)?, b"raw");
    assert_eq!(names(&folder)?.len(), 6);
    Ok(())
}

#[test]
fn test_create_beside_never_takes_a_name_that_another_program_takes_meanwhile() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let raw = folder.path().join("a.raf");
    let taken = folder.path().join("a.cahun");
    let disk = FaultyDisk::with(Stage::Flush, move || {
        let _ = std::fs::write(&taken, "theirs");
    });
    let new = SavedProject::create_beside_on(disk, &raw, project()?)?;
    assert_eq!(new.path(), folder.path().join("a-2.cahun"));
    assert_eq!(std::fs::read(folder.path().join("a.cahun"))?, b"theirs");
    assert_eq!(names(&folder)?, ["a-2.cahun", "a.cahun"]);
    Ok(())
}

#[test]
fn test_create_that_fails_leaves_nothing() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let raw = folder.path().join("a.raf");
    for stage in [Stage::Create, Stage::Write, Stage::Flush, Stage::Rename] {
        let disk = FaultyDisk::failing_at(stage);
        let result = SavedProject::create_beside_on(disk, &raw, project()?);
        assert!(matches!(result, Err(ProjectError::Write(_))), "{stage:?}");
        assert!(names(&folder)?.is_empty(), "{stage:?}");
    }
    let missing = folder.path().join("missing").join("a.raf");
    let result = SavedProject::create_beside(&missing, project()?);
    assert!(matches!(result, Err(ProjectError::Write(_))));
    Ok(())
}

#[test]
fn test_create_at_replaces_a_file_only_if_told_to() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("a.cahun");
    std::fs::write(&path, "mine")?;
    let result = SavedProject::create_at(&path, project()?, Existing::Keep);
    assert!(matches!(result, Err(ProjectError::AlreadyExists)));
    assert_eq!(std::fs::read(&path)?, b"mine");
    for stage in [Stage::Create, Stage::Write, Stage::Flush, Stage::Rename] {
        let disk = FaultyDisk::failing_at(stage);
        let result = SavedProject::create(disk, &path, project()?, ANY);
        assert!(matches!(result, Err(ProjectError::Write(_))), "{stage:?}");
        assert_eq!(std::fs::read(&path)?, b"mine", "{stage:?}");
    }
    SavedProject::create_at(&path, project()?, ANY)?;
    assert!(std::fs::read(&path)? == write(&project()?)?);
    assert_eq!(names(&folder)?, ["a.cahun"]);
    Ok(())
}

#[test]
fn test_save_elsewhere_makes_a_whole_copy() -> Outcome {
    let (folder, path, old) = saved()?;
    let first = open(&path)?;
    let other = folder.path().join("other.cahun");
    let state = State::starting(0.72);
    let mut second = first.save_elsewhere(&other, &state, &project()?.snapshots, Existing::Keep)?;
    assert!(std::fs::read(&other)? == whole(&state)?);
    assert!(std::fs::read(&path)? == old);
    second.save_state(&State::default(), false)?;
    assert!(std::fs::read(&path)? == old);
    // Even once its own file is gone.
    std::fs::remove_file(&path)?;
    first.save_elsewhere(&path, &state, &project()?.snapshots, Existing::Keep)?;
    assert!(std::fs::read(&path)? == whole(&state)?);
    Ok(())
}

#[test]
fn test_save_elsewhere_that_fails_leaves_everything_as_it_was() -> Outcome {
    let (folder, path, old) = saved()?;
    let other = folder.path().join("other.cahun");
    std::fs::write(&other, "mine")?;
    let snapshots = project()?.snapshots;
    for stage in [Stage::Create, Stage::Write, Stage::Flush, Stage::Rename] {
        let first = open_on(FaultyDisk::failing_at(stage), &path)?;
        let result = first.save_elsewhere(&other, &State::default(), &snapshots, ANY);
        assert!(matches!(result, Err(ProjectError::Write(_))), "{stage:?}");
        let free = folder.path().join("free.cahun");
        let result = first.save_elsewhere(&free, &State::default(), &snapshots, Existing::Keep);
        assert!(matches!(result, Err(ProjectError::Write(_))), "{stage:?}");
        assert_eq!(names(&folder)?, ["other.cahun", "photo.cahun"]);
        assert_eq!(std::fs::read(&other)?, b"mine");
        assert!(std::fs::read(&path)? == old);
    }
    // Nor is a file replaced that is not the right one any more.
    let first = open(&path)?;
    let wrong = Existing::ReplaceIf(&|| false);
    let result = first.save_elsewhere(&other, &State::default(), &snapshots, wrong);
    assert!(matches!(result, Err(ProjectError::Replaced)));
    assert_eq!(std::fs::read(&other)?, b"mine");
    assert_eq!(names(&folder)?, ["other.cahun", "photo.cahun"]);
    Ok(())
}

#[test]
fn test_save_writes_the_snapshots_that_it_is_given() -> Outcome {
    let (_folder, path, _) = saved()?;
    let mut saved = open(&path)?;
    let mut snapshots = project()?.snapshots;
    let state = project()?.state;
    snapshots.add("new", LocalTime::default(), state.clone());
    snapshots.rename(1, "renamed");
    for delete in [None, Some(7), Some(1), Some(8)] {
        if let Some(number) = delete {
            assert!(snapshots.delete(number));
        }
        saved.save(&state, &snapshots, false)?;
        let whole = write(&Project {
            snapshots: snapshots.clone(),
            ..project()?
        })?;
        assert!(std::fs::read(&path)? == whole);
        let read = open(&path)?;
        let count = read.project().snapshots.all().len();
        assert_eq!(count, snapshots.all().len());
    }
    Ok(())
}

#[test]
fn test_temporary_names_differ_and_stay_in_the_folder() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let names = [
        Temporary::new(folder.path())?,
        Temporary::new(folder.path())?,
    ];
    assert_ne!(names[0].path(), names[1].path());
    assert!(
        names
            .iter()
            .all(|name| name.path().parent() == Some(folder.path()))
    );
    Ok(())
}

#[test]
fn test_debug_does_not_show_metadata() -> Outcome {
    let (_folder, path, _) = saved()?;
    let text = format!("{:?}", open(&path)?);
    assert!(
        text.contains("photo.cahun") && !text.contains("fields"),
        "{text}"
    );
    Ok(())
}
