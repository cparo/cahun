//! Opening the window, with the files and dialogs that it needs.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context, Result};
use edit_files::{Existing, ProjectError, SavedProject};
use editor_core::export::ExportFormat;
use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;
use editor_core::snapshot::{LocalTime, Snapshots};
use editor_core::state::State;
use editor_ui::{
    CheckedPreset, Choice, ChosenPlace, Export, Faults, Files, NewPreset, OpenPhoto, Opened,
    PlaceChoice, PresetList, PresetProblem, PresetSaveError, Project, ProjectFaults, RawPhoto,
    ReadSnapshot, SaveError, Source, StartError, UpdatedState, WantedSnapshot,
};
use rfd::AsyncFileDialog;

use crate::clock;
use crate::develop::is_project;
use crate::export;
use crate::platform::{self, Platform};
use crate::presets::{self, PresetFiles};
use crate::replacing::{self, OpenFiles, is_own_file, seen, with_ending};

/// Shows the window until the user closes it, with the photo in the file `photo` if there is one.
pub fn open(photo: Option<PathBuf>) -> Result<()> {
    let files = SystemFiles {
        presets: PresetFiles::new(platform::support_folder()),
    };
    editor_ui::run(files, Platform, photo).context("cannot open Cahun's window")
}

/// The system's files and dialogs.
#[derive(Debug, Default)]
pub struct SystemFiles {
    /// The presets, and which was used last. By default, there is no place for either.
    pub presets: PresetFiles,
}

impl Files for SystemFiles {
    fn choose_photo(&self) -> Choice {
        let extensions = ["raf", "RAF", PROJECT_EXTENSION];
        let dialog = AsyncFileDialog::new().add_filter("Raw files and projects", &extensions);
        let chosen = dialog.pick_file();
        Box::pin(async move { chosen.await.map(|file| file.path().to_owned()) })
    }

    fn choose_place(&self, suggested: &Path) -> PlaceChoice {
        let chosen = save_dialog(suggested)
            .add_filter("Cahun projects", &[PROJECT_EXTENSION])
            .save_file();
        Box::pin(async move {
            chosen
                .await
                .map(|file| replacing::chosen(file.path().to_owned()))
        })
    }

    fn choose_export(&self, photo: &Path, format: ExportFormat) -> PlaceChoice {
        let suggested = photo.with_file_name(export::suggested_name(photo, format));
        let chosen = save_dialog(&suggested)
            .add_filter("Images", &image_export::endings(format))
            .save_file();
        Box::pin(async move {
            chosen
                .await
                .map(|file| replacing::chosen(file.path().to_owned()))
        })
    }

    fn read_photo(&self, path: &Path) -> Result<Opened, String> {
        if is_project(path) {
            let (project, faults) = SavedProject::open(path).map_err(project_words)?;
            let faults = faults.map(|faults| {
                Arc::new(ProjectFaults {
                    faults: faults_in_words(&faults.mistakes, faults.updated),
                    text: faults.text,
                    time: clock::local_time(),
                })
            });
            return Ok(Opened {
                sensor: Arc::clone(&project.project().sensor),
                source: Source::Project {
                    state: project.project().state.clone(),
                    snapshots: project.project().snapshots.clone(),
                    faults,
                    project: Arc::new(OpenProject::new(project, &OpenFiles::default())),
                },
            });
        }
        let (sensor, metadata) = raw_import::read_photo(path).map_err(words)?;
        let sensor = Arc::new(sensor);
        // The one that starting a project tries first.
        let project = path.with_extension(PROJECT_EXTENSION);
        Ok(Opened {
            sensor: Arc::clone(&sensor),
            source: Source::Raw {
                raw: Arc::new(RawFile {
                    path: path.to_owned(),
                    files: OpenFiles::default().and_raw(path),
                    sensor,
                    metadata: metadata.map_err(words),
                }),
                project: project.is_file().then_some(project),
            },
        })
    }

    fn choose_preset(&self, is_in_folder: bool) -> Choice {
        let mut dialog = AsyncFileDialog::new();
        // No names are filtered, as a preset can be called anything.
        if let Some(folder) =
            (self.presets.folder()).filter(|folder| is_in_folder && folder.is_dir())
        {
            dialog = dialog.set_directory(folder);
        }
        let chosen = dialog.pick_file();
        Box::pin(async move { chosen.await.map(|file| file.path().to_owned()) })
    }

    fn choose_preset_place(&self, project: &Path) -> PlaceChoice {
        let chosen = save_dialog(&self.presets.suggested_place(project))
            .add_filter("Presets", &[presets::EXTENSION])
            .save_file();
        Box::pin(async move {
            chosen
                .await
                .map(|file| replacing::chosen(file.path().to_owned()))
        })
    }

    fn list_presets(&self) -> Result<PresetList, String> {
        self.presets.list()
    }

    fn read_preset(&self, path: &Path) -> Result<CheckedPreset, PresetProblem> {
        self.presets.read(path)
    }

    fn last_preset(&self) -> Result<Option<PathBuf>, String> {
        self.presets.last()
    }

    fn remember_preset(&self, preset: Option<&Path>) -> Result<(), String> {
        self.presets.remember(preset)
    }

    fn show_presets_folder(&self) -> Result<(), String> {
        self.presets.show_folder(platform::show_folder)
    }

    fn local_time(&self) -> LocalTime {
        clock::local_time()
    }
}

/// The system's dialog for where to save a file, which offers the place `suggested` first.
fn save_dialog(suggested: &Path) -> AsyncFileDialog {
    let suggested = std::path::absolute(suggested).unwrap_or_else(|_| suggested.to_owned());
    let mut dialog = AsyncFileDialog::new();
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    if let Some(folder) = suggested.parent() {
        dialog = dialog.set_directory(folder);
    }
    dialog
}

/// How the name of a project ends.
const PROJECT_EXTENSION: &str = "cahun";

/// An error in words for the user, with its cause, such as what the system said.
pub fn words(error: impl std::error::Error + Send + Sync + 'static) -> String {
    format!("{:#}", anyhow::Error::from(error))
}

/// The same for a project that cannot be opened or a snapshot that cannot be read. Of its mistakes, only the first are listed.
fn project_words(error: ProjectError) -> String {
    match error {
        ProjectError::Mistakes(mistakes) => {
            let lines = presets::listed(&mistakes).join("\n");
            format!("its edits or settings cannot be used:\n{lines}")
        }
        ProjectError::CannotKeep { why, mistakes } => {
            let lines = presets::listed(&mistakes).join("\n");
            format!(
                "this Cahun cannot use some of its edits or settings, and cannot keep them in a snapshot to go on without \
                 them: {why}. What it cannot use:\n{lines}"
            )
        }
        error => words(error),
    }
}

/// These faults in words for the user.
fn faults_in_words(
    mistakes: &[edit_files::Mistake],
    updated: Option<edit_files::UpdatedState>,
) -> Faults {
    Faults {
        mistakes: mistakes.iter().map(ToString::to_string).collect(),
        updated: updated.map(|updated| UpdatedState {
            state: updated.state,
            is_whole: updated.is_whole,
        }),
    }
}

/// Saves a project at this place with `save`, which is told where, and what it may replace there. That is only a file that
/// the user agreed to replace, and that is called a project. `open` are files that it must not replace.
fn save_at(
    place: &ChosenPlace,
    open: &OpenFiles,
    save: impl FnOnce(&Path, Existing<'_>) -> Result<SavedProject, ProjectError>,
) -> Result<SavedProject, String> {
    let place = if is_project(&place.path) {
        place.clone()
    } else {
        with_ending(place, PROJECT_EXTENSION)
    };
    let path = &place.path;
    if open.contain(path) {
        return Err("it is the raw file of the photo, which Cahun never changes".to_owned());
    }
    let is_right = || seen(path) == place.replaces && !open.contain(path);
    let existing = match place.replaces {
        Some(_) => Existing::ReplaceIf(&is_right),
        None => Existing::Keep,
    };
    save(path, existing).map_err(words)
}

/// What was read from a raw file. The file itself is not needed any more.
struct RawFile {
    path: PathBuf,
    /// The same file, which must not be replaced.
    files: OpenFiles,
    sensor: Arc<SensorValues>,
    /// What the raw file says about the photo, or why that could not be read.
    metadata: Result<Metadata, String>,
}

/// Leaves out the metadata, which can be private.
impl fmt::Debug for RawFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("RawFile");
        out.field("path", &self.path).finish_non_exhaustive()
    }
}

impl OpenPhoto for RawFile {
    fn export(&self, export: &Export) -> Result<(), String> {
        export::export(&self.files, export)
    }
}

impl RawPhoto for RawFile {
    fn start_project(
        &self,
        state: &State,
        place: Option<&ChosenPlace>,
    ) -> Result<Arc<dyn Project>, StartError> {
        let project = edit_files::Project {
            sensor: Arc::clone(&self.sensor),
            metadata: self.metadata.clone().map_err(StartError::Other)?,
            snapshots: Snapshots::default(),
            state: state.clone(),
        };
        let project = match place {
            Some(place) => {
                let create = |path: &Path, existing: Existing<'_>| {
                    SavedProject::create_at(path, project, existing)
                };
                // Another place helps in most cases.
                save_at(place, &self.files, create).map_err(StartError::Place)?
            }
            None => {
                let project = SavedProject::create_beside(&self.path, project);
                project.map_err(|error| match error {
                    ProjectError::Write(_) => StartError::Place(words(error)),
                    error => StartError::Other(words(error)),
                })?
            }
        };
        Ok(Arc::new(OpenProject::new(project, &self.files)))
    }
}

/// An open project.
#[derive(Debug)]
struct OpenProject {
    /// Kept apart, since the window asks for it and must not wait for a save.
    path: PathBuf,
    /// The raw file that it was started from, if that was in this window.
    origin: OpenFiles,
    /// The same as in `saved`, which is not at hand during a save.
    sensor: Arc<SensorValues>,
    saved: Mutex<SavedProject>,
}

impl OpenProject {
    fn new(project: SavedProject, origin: &OpenFiles) -> Self {
        Self {
            path: project.path().to_owned(),
            origin: origin.clone(),
            sensor: Arc::clone(&project.project().sensor),
            saved: Mutex::new(project),
        }
    }
}

impl OpenPhoto for OpenProject {
    fn export(&self, export: &Export) -> Result<(), String> {
        export::export(&self.origin.and_project(&self.path), export)
    }
}

impl Project for OpenProject {
    fn path(&self) -> PathBuf {
        self.path.clone()
    }

    fn save(
        &self,
        state: &State,
        snapshots: &Snapshots,
        may_replace: bool,
    ) -> Result<(), SaveError> {
        let mut project = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        let result = project.save(state, snapshots, may_replace);
        result.map_err(|error| match error {
            edit_files::SaveError::Changed => SaveError::Changed,
            edit_files::SaveError::Gone => SaveError::Gone,
            edit_files::SaveError::Failed(error) => SaveError::Failed(words(error)),
        })
    }

    fn save_elsewhere(
        &self,
        place: &ChosenPlace,
        state: &State,
        snapshots: &Snapshots,
    ) -> Result<Option<Arc<dyn Project>>, SaveError> {
        if is_own_file(&place.path, &self.path) {
            return self.save(state, snapshots, false).map(|()| None);
        }
        let project = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        let save = |path: &Path, existing: Existing<'_>| {
            project.save_elsewhere(path, state, snapshots, existing)
        };
        let project = save_at(place, &self.origin, save).map_err(SaveError::Failed)?;
        Ok(Some(Arc::new(OpenProject::new(project, &self.origin))))
    }

    fn read_snapshot(&self, wanted: &WantedSnapshot) -> Result<ReadSnapshot, String> {
        let WantedSnapshot {
            snapshot,
            current,
            snapshots,
        } = wanted;
        let layout = &self.sensor.calibration().layout;
        let edit_files::CheckedState {
            state,
            mistakes,
            updated,
        } = edit_files::read_snapshot(snapshot, layout).map_err(project_words)?;
        let has_faults = !mistakes.is_empty();
        let is_kept = |snapshots: &[_]| edit_files::is_kept(current, snapshots, layout);
        let is_current = is_kept(std::slice::from_ref(snapshot));
        Ok(ReadSnapshot {
            state,
            faults: has_faults.then(|| faults_in_words(&mistakes, updated)),
            is_current,
            is_current_kept: is_current || is_kept(snapshots.all()),
        })
    }

    fn save_preset(&self, preset: &NewPreset) -> Result<(), PresetSaveError> {
        presets::save(&self.origin.and_project(&self.path), preset)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::compose::{Guide, Spiral};
    use editor_core::develop::{Demosaicing, SensorStage};
    use editor_core::snapshot::{Kept, KeptText, Snapshot};
    use test_files::folder::{TemporaryFolder, link};
    use test_files::project::altered;

    use super::*;
    use crate::replacing::chosen;

    /// Reads a file with this name and content for the window, and checks that the file does not change.
    fn read(
        name: &str,
        content: &[u8],
    ) -> Result<Result<Arc<SensorValues>, String>, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join(name);
        std::fs::write(&path, content)?;
        let result = SystemFiles::default().read_photo(&path);
        assert!(std::fs::read(&path)? == content, "{name} changed");
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
        Ok(result.map(|opened| opened.sensor))
    }

    #[test]
    fn test_read_photo_reads_a_raw_file() -> Result<(), Box<dyn Error>> {
        let sensor = read("photo.raf", &test_files::raw::raf())??;
        assert_eq!(sensor.values()[1], test_files::raw::sensor_value(1));
        Ok(())
    }

    #[test]
    fn test_read_photo_says_what_is_wrong_with_truncated_files() -> Result<(), Box<dyn Error>> {
        let whole = test_files::raw::raf();
        for length in 0..whole.len() {
            let result = read("photo.raf", &whole[..length])?;
            let problem = result.err().ok_or(format!("{length} bytes were enough"))?;
            assert!(!problem.is_empty(), "{length}");
        }
        Ok(())
    }

    #[test]
    fn test_read_photo_never_panics_on_corrupted_files() -> Result<(), Box<dyn Error>> {
        let whole = test_files::raw::raf();
        let mut refused = 0;
        for at in 0..whole.len() {
            let mut corrupted = whole.clone();
            corrupted[at] = !corrupted[at];
            // Many a changed value still makes a photo, such as one of the sensor's.
            refused += usize::from(read("photo.raf", &corrupted)?.is_err());
        }
        assert!(refused > 0);
        Ok(())
    }

    #[test]
    fn test_read_photo_refuses_damaged_projects_and_missing_files() -> Result<(), Box<dyn Error>> {
        for name in ["photo.cahun", "PHOTO.CAHUN"] {
            let problem = read(name, b"anything")?.err();
            assert_eq!(
                problem.as_deref(),
                Some("it is not a Cahun project, or its end is missing")
            );
        }
        for name in ["no such file.raf", "no such file.cahun"] {
            let problem = SystemFiles::default().read_photo(Path::new(name)).err();
            let problem = problem.ok_or("read a missing file")?;
            // With what the system said about it.
            assert!(
                problem.starts_with("the file could not be read: "),
                "{problem}"
            );
        }
        Ok(())
    }

    /// A folder with a made-up raw file, and its place.
    fn with_raw() -> Result<(TemporaryFolder, PathBuf), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("DSCF0001.RAF");
        std::fs::write(&path, test_files::raw::raf())?;
        Ok((folder, path))
    }

    /// A raw file as it was opened: the way to start a project, and the project it has.
    type OpenedRaw = (Arc<dyn RawPhoto>, Option<PathBuf>);

    fn open_raw(path: &Path) -> Result<OpenedRaw, Box<dyn Error>> {
        match SystemFiles::default().read_photo(path)?.source {
            Source::Raw { raw, project } => Ok((raw, project)),
            Source::Project { .. } => Err("not a raw file".into()),
        }
    }

    fn open_project(path: &Path) -> Result<(Arc<dyn Project>, State), Box<dyn Error>> {
        match SystemFiles::default().read_photo(path)?.source {
            Source::Project { project, state, .. } => Ok((project, state)),
            Source::Raw { .. } => Err("not a project".into()),
        }
    }

    /// Saves the project at this place, and gives the one there, or else `None`.
    fn save_as(
        project: &Arc<dyn Project>,
        place: &ChosenPlace,
        state: &State,
        snapshots: &Snapshots,
    ) -> Result<Option<Arc<dyn Project>>, String> {
        let saved = project.save_elsewhere(place, state, snapshots);
        saved.map_err(|error| format!("{error:?}"))
    }

    /// A folder with a raw file and its project, which has one snapshot, and the places of both.
    fn with_project() -> Result<(TemporaryFolder, PathBuf, PathBuf), Box<dyn Error>> {
        let (folder, raw) = with_raw()?;
        let project = open_raw(&raw)?.0.start_project(&State::default(), None);
        let project = project.map_err(|error| format!("{error:?}"))?;
        let saved = project.save(&State::default(), &snapshots(), false);
        saved.map_err(|error| format!("{error:?}"))?;
        Ok((folder, raw, project.path()))
    }

    /// A new state for the made-up raw file, as it is once it was saved.
    fn starting(highlight_room: f32) -> State {
        State {
            sensor_stage: SensorStage {
                demosaicing: Some(Demosaicing::Markesteijn1),
                ..SensorStage::default()
            },
            ..State::starting(highlight_room)
        }
    }

    /// One snapshot, with a made-up time.
    fn snapshots() -> Snapshots {
        let time = LocalTime {
            year: 2027,
            month: 1,
            day: 2,
            offset: -210,
            ..LocalTime::default()
        };
        let mut snapshots = Snapshots::default();
        snapshots.add("soft", time, starting(0.72));
        snapshots
    }

    /// The names in this folder.
    fn names(folder: &TemporaryFolder) -> std::io::Result<Vec<String>> {
        let entries = std::fs::read_dir(folder.path())?;
        let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
        let mut names = names.collect::<std::io::Result<Vec<_>>>()?;
        names.sort();
        Ok(names)
    }

    #[test]
    fn test_save_elsewhere_makes_a_copy_and_leaves_the_first_project() -> Result<(), Box<dyn Error>>
    {
        let (folder, raw, first) = with_project()?;
        let (original, saved) = (std::fs::read(&raw)?, std::fs::read(&first)?);
        let (project, _) = open_project(&first)?;
        // With a change that the first project does not have yet.
        let (state, mut snapshots) = (starting(1.72), snapshots());
        snapshots.add("", LocalTime::default(), state.clone());
        // The ending is added if it is missing.
        let copy = save_as(
            &project,
            &chosen(folder.path().join("b")),
            &state,
            &snapshots,
        )?;
        let copy = copy.ok_or("no other project")?;
        assert_eq!(copy.path(), folder.path().join("b.cahun"));
        // What is changed then goes only there.
        snapshots.rename(1, "hard");
        let result = copy.save(&state, &snapshots, false);
        assert_eq!(result, Ok(()));
        assert!(std::fs::read(&first)? == saved);
        assert!(std::fs::read(&raw)? == original);
        assert_eq!(
            names(&folder)?,
            ["DSCF0001.RAF", "DSCF0001.cahun", "b.cahun"]
        );

        let (first, second) = (
            edit_files::read_project(&first)?,
            edit_files::read_project(&copy.path())?,
        );
        assert_eq!(
            (second.sensor, second.metadata),
            (first.sensor, first.metadata)
        );
        assert_eq!(second.state, state);
        let times = second.snapshots.all().iter().map(|one| one.time.offset);
        assert_eq!(times.collect::<Vec<_>>(), [-210, 0]);
        let found = second.snapshots.all().iter().map(|one| &*one.name);
        assert_eq!(found.collect::<Vec<_>>(), ["hard", ""]);
        // The copy is protected as the first was.
        std::fs::write(copy.path(), "theirs")?;
        let result = copy.save(&state, &snapshots, false);
        assert_eq!(result, Err(SaveError::Changed));
        Ok(())
    }

    #[test]
    fn test_save_elsewhere_at_the_project_itself_is_an_ordinary_save() -> Result<(), Box<dyn Error>>
    {
        let (folder, _, first) = with_project()?;
        let (project, _) = open_project(&first)?;
        let mut places = vec![
            first.clone(),
            folder.path().join(".").join("DSCF0001.cahun"),
        ];
        // Where the system takes both for the same.
        let other_case = folder.path().join("dscf0001.CAHUN");
        if other_case.exists() {
            places.push(other_case);
        }
        for (place, room) in places.into_iter().zip([0.72, 1.72, 0.5]) {
            let state = starting(room);
            let saved = save_as(&project, &chosen(place), &state, &snapshots())?;
            assert!(saved.is_none());
            assert_eq!(open_project(&first)?.1, state);
        }
        assert_eq!(names(&folder)?, ["DSCF0001.RAF", "DSCF0001.cahun"]);
        // With the same protection.
        std::fs::write(&first, "theirs")?;
        let state = State::default();
        let result = project.save_elsewhere(&chosen(first.clone()), &state, &snapshots());
        assert!(matches!(result, Err(SaveError::Changed)), "{result:?}");
        assert_eq!(std::fs::read(&first)?, b"theirs");
        Ok(())
    }

    #[test]
    fn test_save_elsewhere_follows_a_link_only_if_it_is_the_open_project()
    -> Result<(), Box<dyn Error>> {
        let (folder, _, first) = with_project()?;
        let (open, other) = (
            folder.path().join("open.cahun"),
            folder.path().join("other.cahun"),
        );
        if !link(&first, &open) || !link(&first, &other) {
            return Ok(());
        }
        let (project, _) = open_project(&open)?;
        // The link that is open, and the file that it leads to.
        for (place, room) in [(&open, 0.72), (&first, 1.72)] {
            let state = starting(room);
            let saved = save_as(&project, &chosen(place.clone()), &state, &snapshots())?;
            assert!(saved.is_none());
            assert!(std::fs::symlink_metadata(&open)?.is_symlink());
            assert_eq!(open_project(&first)?.1, state);
        }
        // Another link to it is replaced itself.
        let saved = std::fs::read(&first)?;
        let copy = save_as(
            &project,
            &chosen(other.clone()),
            &State::default(),
            &snapshots(),
        )?;
        assert!(copy.is_some());
        assert!(!std::fs::symlink_metadata(&other)?.is_symlink());
        assert!(std::fs::read(&first)? == saved);
        assert_eq!(open_project(&other)?.1.chain, State::default().chain);
        Ok(())
    }

    #[test]
    fn test_save_elsewhere_never_replaces_the_raw_file() -> Result<(), Box<dyn Error>> {
        let (folder, raw, _) = with_project()?;
        let original = std::fs::read(&raw)?;
        let project = open_raw(&raw)?.0.start_project(&State::default(), None);
        let project = project.map_err(|error| format!("{error:?}"))?;
        let save = |place: &Path| {
            let place = chosen(place.to_owned());
            save_as(&project, &place, &State::default(), &snapshots())
        };
        // Its own name gets another ending.
        let copy = save(&raw)?.ok_or("no other project")?;
        assert_eq!(copy.path(), folder.path().join("DSCF0001.RAF.cahun"));
        // Under a name like that of a project, it is refused.
        let (hard, soft) = (
            folder.path().join("hard.cahun"),
            folder.path().join("soft.cahun"),
        );
        std::fs::hard_link(&raw, &hard)?;
        let has_link = link(&raw, &soft);
        let before = names(&folder)?;
        for place in [Some(&hard), has_link.then_some(&soft)]
            .into_iter()
            .flatten()
        {
            let problem = save(place).err().ok_or("replaced the raw file")?;
            assert!(problem.contains("raw file"), "{problem}");
            // The same when a project is started.
            let start = open_raw(&raw)?.0;
            let start = start.start_project(&State::default(), Some(&chosen(place.clone())));
            assert!(matches!(start, Err(StartError::Place(_))), "{start:?}");
            assert!(std::fs::read(place)? == original);
        }
        assert!(std::fs::read(&raw)? == original);
        assert_eq!(names(&folder)?, before);
        Ok(())
    }

    #[test]
    fn test_save_elsewhere_replaces_only_what_the_user_agreed_to() -> Result<(), Box<dyn Error>> {
        let (folder, _, first) = with_project()?;
        let (project, _) = open_project(&first)?;
        let place = folder.path().join("b.cahun");
        let save = |place: &ChosenPlace| save_as(&project, place, &State::default(), &snapshots());
        // There was nothing when the dialog closed.
        let free = chosen(place.clone());
        std::fs::write(&place, "theirs")?;
        assert!(save(&free).is_err());
        // It is another file now.
        let old = chosen(place.clone());
        std::fs::write(&place, "theirs, and longer")?;
        assert!(save(&old).is_err());
        assert_eq!(std::fs::read(&place)?, b"theirs, and longer");
        // The name got its ending only later.
        std::fs::write(folder.path().join("b"), "mine")?;
        assert!(save(&chosen(folder.path().join("b"))).is_err());
        // Nor can it be a folder, or in none.
        std::fs::create_dir(folder.path().join("c.cahun"))?;
        assert!(save(&chosen(folder.path().join("c.cahun"))).is_err());
        assert!(save(&chosen(folder.path().join("no").join("d.cahun"))).is_err());
        assert_eq!(
            names(&folder)?,
            ["DSCF0001.RAF", "DSCF0001.cahun", "b", "b.cahun", "c.cahun"]
        );
        // The file that the dialog asked about is replaced.
        assert!(save(&chosen(place.clone()))?.is_some());
        assert!(open_project(&place).is_ok());
        Ok(())
    }

    #[test]
    fn test_read_snapshot_compares_it_and_lists_its_mistakes() -> Result<(), Box<dyn Error>> {
        let (_folder, _, first) = with_project()?;
        let (project, _) = open_project(&first)?;
        let all = edit_files::read_project(&first)?.snapshots;
        let read = |current: &State, snapshots: &Snapshots| {
            project.read_snapshot(&WantedSnapshot {
                snapshot: snapshots.all().first().ok_or("no snapshot")?.clone(),
                current: current.clone(),
                snapshots: snapshots.clone(),
            })
        };
        let kept = starting(0.72);
        let expected = |is_current, is_current_kept| ReadSnapshot {
            state: kept.clone(),
            faults: None,
            is_current,
            is_current_kept,
        };
        assert_eq!(read(&kept, &all)?, expected(true, true));
        assert_eq!(read(&State::default(), &all)?, expected(false, false));
        let mut more = all.clone();
        more.add("", LocalTime::default(), State::default());
        assert_eq!(read(&State::default(), &more)?, expected(false, true));

        // A project from elsewhere can have one that this Cahun cannot use.
        let header = "name = ''\ntime = 2027-01-02T03:04:05Z\n";
        let text = KeptText {
            content: format!("{header}[[edit]]\ntype = \"magic\"\n"),
            name: "".into(),
            name_at: 7..9,
        };
        let text = Kept::Text(Arc::new(text));
        let faulty = vec![Snapshot::new(1, "".into(), LocalTime::default(), text)];
        let faulty = Snapshots::new(faulty).ok_or("out of order")?;
        // It is never the same as the current state, even if that is all that is left of it.
        let found = read(&State::default(), &faulty)?;
        assert!(!found.is_current && !found.is_current_kept);
        assert_eq!(found.state, State::default());
        let faults = found.faults.ok_or("no faults")?;
        let [mistake] = faults.mistakes.as_slice() else {
            return Err(format!("{faults:?}").into());
        };
        assert!(
            mistake.contains("magic") && mistake.contains("line 4"),
            "{mistake}"
        );
        assert_eq!(faults.updated, None);
        Ok(())
    }

    #[test]
    fn test_faulty_project_opens_without_its_faults_and_keeps_them() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw()?;
        let project = open_raw(&raw)?.0.start_project(&starting(0.72), None);
        let path = project.map_err(|error| format!("{error:?}"))?.path();
        let (known, unknown) = ("\"exposure\"", "\"magical!\"");
        let content = altered(&std::fs::read(&path)?, "edits.toml", known, unknown);
        let content = content.ok_or("no edit")?;
        std::fs::write(&path, &content)?;

        let before = std::fs::metadata(&path)?.modified()?;
        let opened = SystemFiles::default().read_photo(&path)?;
        // Opening it changes nothing, whatever the user says then.
        assert!(std::fs::read(&path)? == content);
        assert_eq!(std::fs::metadata(&path)?.modified()?, before);
        assert_eq!(names(&folder)?, ["DSCF0001.RAF", "DSCF0001.cahun"]);
        let Source::Project {
            project,
            state,
            mut snapshots,
            faults,
        } = opened.source
        else {
            return Err("not a project".into());
        };
        let faults = faults.ok_or("no faults")?;
        assert_eq!(
            (faults.faults.mistakes.len(), &faults.faults.updated),
            (1, &None)
        );
        assert!(faults.faults.mistakes[0].contains("magical!"));
        assert!(faults.text.contains(unknown));
        assert_eq!(state.chain.edits, starting(0.72).chain.edits[1..]);

        let kept = Kept::Loaded(Arc::clone(&faults.text));
        snapshots.add_kept(Snapshot::IGNORED, faults.time, kept);
        assert_eq!(project.save(&state, &snapshots, false), Ok(()));
        // The command line can use it now, and the window asks again only when the snapshot is to be restored.
        let saved = edit_files::read_project(&path)?;
        assert_eq!(saved.state, state);
        let wanted = WantedSnapshot {
            snapshot: saved.snapshots.all().first().ok_or("none")?.clone(),
            current: state.clone(),
            snapshots: saved.snapshots.clone(),
        };
        let (project, _) = open_project(&path)?;
        let read = project.read_snapshot(&wanted)?;
        assert_eq!(read.state, state);
        assert!(
            read.faults
                .is_some_and(|faults| faults.mistakes[0].contains("magical!"))
        );
        Ok(())
    }

    #[test]
    fn test_project_words_lists_only_the_first_mistakes() {
        let mistake = |line| edit_files::Mistake {
            line,
            problem: "wrong".into(),
        };
        for make in [ProjectError::Mistakes as fn(_) -> _, |mistakes| {
            ProjectError::CannotKeep {
                why: "no room",
                mistakes,
            }
        }] {
            let message = project_words(make((1..=100_000).map(mistake).collect()));
            assert!(message.contains("\nline 1: ") && message.contains("and 99800 more"));
            assert!(message.lines().count() < 210);
        }
    }

    #[test]
    fn test_start_project_saves_the_photo_whole_beside_its_raw_file() -> Result<(), Box<dyn Error>>
    {
        let (folder, path) = with_raw()?;
        let (raw, existing) = open_raw(&path)?;
        assert_eq!(existing, None);
        let original = std::fs::read(&path)?;
        let project = raw
            .start_project(&State::starting(1.72), None)
            .map_err(|error| format!("{error:?}"))?;
        assert_eq!(project.path(), folder.path().join("DSCF0001.cahun"));
        assert!(std::fs::read(&path)? == original);
        let saved = edit_files::read_project(&project.path())?;
        assert_eq!(*saved.sensor, raw_import::read_sensor_values(&path)?);
        assert_eq!(saved.metadata, raw_import::read_metadata(&path)?);

        // Opened again, the raw file offers it. Another project gets another name.
        let (raw, existing) = open_raw(&path)?;
        assert_eq!(existing, Some(project.path()));
        let second = raw.start_project(&State::default(), None);
        let second = second.map_err(|error| format!("{error:?}"))?;
        assert_eq!(second.path(), folder.path().join("DSCF0001-2.cahun"));
        assert!(std::fs::read(&path)? == original);
        Ok(())
    }

    #[test]
    fn test_save_is_there_when_the_project_is_opened_again() -> Result<(), Box<dyn Error>> {
        let (folder, path) = with_raw()?;
        let started = open_raw(&path)?.0.start_project(&State::default(), None);
        let place = started.map_err(|error| format!("{error:?}"))?.path();
        let (project, state) = open_project(&place)?;
        assert_eq!(state.chain, State::default().chain);
        let changed = State {
            chain: State::starting(0.72).chain,
            ..state
        };
        let none = Snapshots::default();
        assert_eq!(project.save(&changed, &none, false), Ok(()));
        assert_eq!(open_project(&place)?.1, changed);

        let other = folder.path().join("other.cahun");
        let elsewhere = save_as(&project, &chosen(other.clone()), &changed, &none)?;
        let elsewhere = elsewhere.ok_or("no other project")?;
        assert_eq!(elsewhere.path(), other);
        std::fs::write(&place, "theirs")?;
        assert_eq!(
            project.save(&changed, &none, false),
            Err(SaveError::Changed)
        );
        std::fs::remove_file(&place)?;
        assert_eq!(project.save(&changed, &none, false), Err(SaveError::Gone));
        assert_eq!(elsewhere.save(&State::default(), &none, false), Ok(()));
        Ok(())
    }

    #[test]
    fn test_save_keeps_the_last_guide_without_a_compose_edit() -> Result<(), Box<dyn Error>> {
        let (_folder, path) = with_raw()?;
        let started = open_raw(&path)?.0.start_project(&State::default(), None);
        let place = started.map_err(|error| format!("{error:?}"))?.path();
        let (project, state) = open_project(&place)?;
        assert_eq!(state.last_guide, None);
        for guide in [
            Guide::Diagonals,
            Guide::None,
            Guide::GoldenRatio(Some(Spiral::default())),
        ] {
            let last_guide = Some(guide);
            let changed = State {
                last_guide,
                ..state.clone()
            };
            assert!(!changed.chain.has_compose());
            assert_eq!(project.save(&changed, &Snapshots::default(), false), Ok(()));
            let (_, again) = open_project(&place)?;
            assert_eq!((again.last_guide, again.next_guide()), (last_guide, guide));
        }
        Ok(())
    }

    #[test]
    fn test_start_project_says_when_another_place_may_help() -> Result<(), Box<dyn Error>> {
        let (folder, path) = with_raw()?;
        let (raw, _) = open_raw(&path)?;
        let missing = folder.path().join("missing").join("a.cahun");
        let result = raw.start_project(&State::default(), Some(&chosen(missing)));
        assert!(matches!(result, Err(StartError::Place(_))), "{result:?}");
        Ok(())
    }

    #[test]
    fn test_start_project_never_replaces_a_raw_file() -> Result<(), Box<dyn Error>> {
        let (folder, path) = with_raw()?;
        let original = std::fs::read(&path)?;
        let (raw, _) = open_raw(&path)?;
        // Even if the user chose it, and agreed to replace it.
        for expected in [true, false] {
            let result = raw.start_project(&State::default(), Some(&chosen(path.clone())));
            assert_eq!(result.is_ok(), expected, "{result:?}");
            assert!(std::fs::read(&path)? == original);
        }
        assert!(folder.path().join("DSCF0001.RAF.cahun").exists());
        // A project may be replaced.
        let place = folder.path().join("mine.cahun");
        std::fs::write(&place, "old")?;
        assert!(
            raw.start_project(&State::default(), Some(&chosen(place.clone())))
                .is_ok()
        );
        assert!(open_project(&place).is_ok());
        Ok(())
    }
}
