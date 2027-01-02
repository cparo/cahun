//! Exporting from the window: which file may be replaced, and which never. The image itself comes from `develop`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use editor_core::export::ExportFormat;
use editor_ui::{Export, ExportPlace, SeenFile};
use image_export::{Existing, ExportError};

use crate::develop::create;
use crate::platform::file_id;

/// A file that the open photo is in or came from.
#[derive(Debug)]
struct OpenFile {
    path: PathBuf,
    /// Tells it from every other file, if it was asked for when the file was opened. So the file is known even if it was
    /// moved since.
    id: Option<(u64, u64)>,
}

/// The files that an export must not replace.
#[derive(Debug, Clone, Default)]
pub struct OpenFiles(Vec<Arc<OpenFile>>);

impl OpenFiles {
    /// These files and the raw file at `path`, which Cahun never changes.
    pub fn and_raw(&self, path: &Path) -> Self {
        self.and(path, file_id(path).ok())
    }

    /// These files and the project at `path`. Each save puts another file there, so that only its path tells.
    pub fn and_project(&self, path: &Path) -> Self {
        self.and(path, None)
    }

    fn and(&self, path: &Path, id: Option<(u64, u64)>) -> Self {
        let path = path.to_owned();
        let new = Arc::new(OpenFile { path, id });
        Self(self.0.iter().cloned().chain([new]).collect())
    }

    /// Whether `path` leads to one of them, through a link or under another name too.
    fn contain(&self, path: &Path) -> bool {
        let Ok(found) = file_id(path) else {
            return false;
        };
        let is_it = |open: &Arc<OpenFile>| {
            open.id == Some(found) || file_id(&open.path).is_ok_and(|id| id == found)
        };
        self.0.iter().any(is_it)
    }
}

/// The name that the save dialog offers first for an export of the photo in the file `photo`.
pub fn suggested_name(photo: &Path, format: ExportFormat) -> String {
    let name = photo.file_stem().unwrap_or_default().to_string_lossy();
    let ending = image_export::endings(format);
    format!("{name}-export.{}", ending.first().unwrap_or(&""))
}

/// The place that the user chose, with the file that is there now. To be called as soon as the dialog closes: what is
/// there then is what the dialog asked about.
pub fn chosen(path: PathBuf) -> ExportPlace {
    let replaces = seen(&path);
    ExportPlace { path, replaces }
}

/// What the file at `path` looks like now. `None` if there is none, or something that is no file. The dialog does not
/// ask about a link that leads nowhere either.
fn seen(path: &Path) -> Option<SeenFile> {
    let found = std::fs::metadata(path).ok()?;
    found.is_file().then_some(())?;
    Some(SeenFile {
        id: file_id(path).ok()?,
        length: found.len(),
        modified: found.modified().ok(),
    })
}

/// The place as it is for this format. If the name does not end as the format's files do, it gets the usual ending. The
/// user has not agreed to replace a file with that name.
fn with_ending(place: &ExportPlace, format: ExportFormat) -> ExportPlace {
    if image_export::format_from_name(&place.path) == Some(format) {
        return place.clone();
    }
    let mut path = place.path.as_os_str().to_owned();
    for part in image_export::endings(format)
        .first()
        .iter()
        .flat_map(|ending| [".", ending])
    {
        path.push(part);
    }
    ExportPlace {
        path: path.into(),
        replaces: None,
    }
}

/// Creates the image file of this export. `open` are the files that it must not replace.
///
/// # Errors
///
/// When it was abandoned or anything went wrong, in plain words for the user. What was there is then as it was, and
/// nothing is left behind.
pub fn export(open: &OpenFiles, export: &Export) -> Result<(), String> {
    let Export {
        sensor,
        state,
        place,
        workers,
    } = export;
    let ExportPlace { path, replaces } = with_ending(place, state.export.format);
    if open.contain(&path) {
        return Err(
            "it is a file of the photo that is open, which an export never replaces".to_owned(),
        );
    }
    let is_right = || seen(&path) == replaces && !open.contain(&path);
    let existing = match replaces {
        Some(_) => Existing::ReplaceIf(&is_right),
        None => Existing::Keep,
    };
    // Asked again once the image is complete. This only spares the wait.
    let problem = match existing {
        _ if std::fs::symlink_metadata(&path).is_err() => None,
        Existing::Keep => Some(ExportError::AlreadyExists),
        Existing::ReplaceIf(is_right) => (!is_right()).then_some(ExportError::Changed),
    };
    if let Some(problem) = problem {
        return Err(problem.to_string());
    }
    let created = create(sensor, state, &path, existing, workers);
    // What there is to warn about was said when the photo was opened.
    created.map(|_| ()).map_err(|error| format!("{error:#}"))
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::process::Command;

    use editor_core::export::{ChromaSubsampling, ExportSettings, JpegQuality, JpegSettings};
    use editor_core::state::State;
    use editor_core::workers::{AbandonSwitch, RightOfWay, Workers};
    use editor_ui::{Files, OpenPhoto, Opened, Project, RawPhoto, Source};
    use test_files::folder::TemporaryFolder;

    use super::*;
    use crate::arguments::ExportOptions;
    use crate::develop::develop;
    use crate::window::SystemFiles;

    /// A photo that is open in the window.
    struct Open {
        photo: Arc<dyn OpenPhoto>,
        opened: Opened,
        state: State,
    }

    impl Open {
        fn new(path: &Path) -> Result<Self, String> {
            let opened = SystemFiles::default().read_photo(path)?;
            let (photo, state): (Arc<dyn OpenPhoto>, _) = match &opened.source {
                Source::Raw { raw, .. } => {
                    let room = opened.sensor.calibration().highlight_room;
                    (Arc::<dyn RawPhoto>::clone(raw), State::starting(room))
                }
                Source::Project { project, state } => {
                    (Arc::<dyn Project>::clone(project), state.clone())
                }
            };
            Ok(Self {
                photo,
                opened,
                state,
            })
        }

        /// What an export to this place needs.
        fn to(&self, place: ExportPlace) -> Export {
            Export {
                sensor: Arc::clone(&self.opened.sensor),
                state: self.state.clone(),
                place,
                workers: Workers::in_background(&RightOfWay::default()),
            }
        }

        /// Exports to `path`, which the user has chosen just now.
        fn export(&self, path: &Path) -> Result<(), String> {
            self.photo.export(&self.to(chosen(path.to_owned())))
        }
    }

    /// A folder with the made-up raw file under this name, and its place.
    fn with_raw(name: &str) -> Result<(TemporaryFolder, PathBuf), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join(name);
        std::fs::write(&path, test_files::raw::raf())?;
        Ok((folder, path))
    }

    /// Starts a project for an open raw file with this state.
    fn start(open: &Open, state: &State) -> Result<PathBuf, Box<dyn Error>> {
        let Source::Raw { raw, .. } = &open.opened.source else {
            return Err("not a raw file".into());
        };
        let started = raw.start_project(state, None);
        Ok(started.map_err(|error| format!("{error:?}"))?.path())
    }

    fn names(folder: &TemporaryFolder) -> std::io::Result<Vec<String>> {
        let entries = std::fs::read_dir(folder.path())?;
        let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
        let mut names = names.collect::<std::io::Result<Vec<_>>>()?;
        names.sort();
        Ok(names)
    }

    /// Makes a symbolic link. Gives whether that worked: the standard library makes them in another way on each system.
    fn link(to: &Path, at: &Path) -> bool {
        let _ = Command::new("ln").arg("-s").args([to, at]).status();
        std::fs::symlink_metadata(at).is_ok_and(|link| link.is_symlink())
    }

    const OPEN: &str = "it is a file of the photo that is open, which an export never replaces";
    const TAKEN: &str = "there is already a file with that name";
    const CHANGED: &str = "the file with that name has changed since it was chosen";

    #[test]
    fn test_export_gives_the_same_file_as_the_command_line() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let original = std::fs::read(&raw)?;
        let jpeg = JpegSettings {
            quality: JpegQuality::new(83).ok_or("no quality")?,
            chroma_subsampling: ChromaSubsampling::Ratio420,
        };
        for format in [ExportFormat::Jpeg, ExportFormat::Tiff] {
            let mut state = State::starting(0.72);
            state.export = ExportSettings { format, jpeg };
            let project = start(&Open::new(&raw)?, &state)?;
            for source in [&raw, &project] {
                let mut open = Open::new(source)?;
                open.state.export.format = format;
                let name = |by| {
                    folder
                        .path()
                        .join(format!("{by}.{}", image_export::endings(format)[0]))
                };
                let (window, command) = (name("window"), name("command"));
                open.export(&window)?;
                let options = ExportOptions {
                    format,
                    ..ExportOptions::default()
                };
                develop(source, None, &command, &options)?;
                let files = [&window, &command].map(std::fs::read);
                let [window_file, command_file] = files;
                assert!(window_file? == command_file?, "{source:?} {format:?}");
                std::fs::remove_file(window)?;
                std::fs::remove_file(command)?;
            }
            std::fs::remove_file(project)?;
        }
        assert!(std::fs::read(&raw)? == original);
        assert_eq!(names(&folder)?, ["a.raf"]);
        Ok(())
    }

    #[test]
    fn test_export_with_a_preset_gives_the_same_file_as_the_command_line()
    -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let preset = folder.path().join("look.toml");
        let edits = "[sensor_stage]\nwhite_balance = { temperature = 4000, tint = 8 }\n\
                     noise_reduction = { amount = 0.4 }\n\
                     [[edit]]\ntype = \"exposure\"\nstops = 0.7\n\
                     [[edit]]\ntype = \"tone curve\"\n[[edit]]\ntype = \"sharpening\"\n";
        for (format, name) in [(ExportFormat::Jpeg, "jpeg"), (ExportFormat::Tiff, "tiff")] {
            let text = format!(
                "format_version = 1\n[export]\nformat = \"{name}\"\n[jpeg_export]\nquality = 80\n{edits}"
            );
            std::fs::write(&preset, &text)?;
            let read = SystemFiles::default().read_preset(&preset);
            let read = read.map_err(|problem| format!("{problem:?}"))?;
            assert!(read.mistakes.is_empty());
            let ending = image_export::endings(format)[0];
            let command = folder.path().join(format!("command.{ending}"));
            let options = ExportOptions {
                format,
                ..ExportOptions::default()
            };
            develop(&raw, Some(&preset), &command, &options)?;
            let command = std::fs::read(command)?;
            // From the raw file, from a project started with it, and from that project opened again.
            let window = folder.path().join(format!("window.{ending}"));
            let mut open = Open::new(&raw)?;
            open.state = read.state;
            open.export(&window)?;
            assert!(std::fs::read(&window)? == command, "{name}");
            let project = start(&open, &open.state)?;
            Open::new(&project)?.export(&window)?;
            assert!(std::fs::read(&window)? == command, "{name}");
            std::fs::remove_file(project)?;
            assert_eq!(std::fs::read(&preset)?, text.as_bytes());
        }
        Ok(())
    }

    #[test]
    fn test_export_replaces_the_file_that_was_chosen() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let path = folder.path().join("a-export.jpg");
        open.export(&path)?;
        let first = std::fs::read(&path)?;
        for old in [&b"old"[..], b"", &first] {
            std::fs::write(&path, old)?;
            open.export(&path)?;
            assert!(std::fs::read(&path)? == first);
        }
        // If it has gone meanwhile, nothing is replaced.
        let export = open.to(chosen(path.clone()));
        std::fs::remove_file(&path)?;
        open.photo.export(&export)?;
        assert!(std::fs::read(&path)? == first);
        assert_eq!(names(&folder)?, ["a-export.jpg", "a.raf"]);
        Ok(())
    }

    #[test]
    fn test_export_never_replaces_what_the_user_was_not_asked_about() -> Result<(), Box<dyn Error>>
    {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let path = folder.path().join("a-export.jpg");
        // It appeared after the dialog had closed.
        let export = open.to(chosen(path.clone()));
        std::fs::write(&path, "theirs")?;
        assert_eq!(open.photo.export(&export), Err(TAKEN.to_owned()));
        assert_eq!(std::fs::read(&path)?, b"theirs");
        // It was changed, or replaced by another file, since.
        let export = open.to(chosen(path.clone()));
        std::fs::write(&path, "changed by them")?;
        assert_eq!(open.photo.export(&export), Err(CHANGED.to_owned()));
        let export = open.to(chosen(path.clone()));
        let other = folder.path().join("other");
        std::fs::write(&other, "another file")?;
        std::fs::rename(&other, &path)?;
        assert_eq!(open.photo.export(&export), Err(CHANGED.to_owned()));
        assert_eq!(std::fs::read(&path)?, b"another file");
        // A folder is no file to replace.
        let taken = folder.path().join("folder.jpg");
        std::fs::create_dir(&taken)?;
        assert_eq!(open.export(&taken), Err(TAKEN.to_owned()));
        assert_eq!(names(&folder)?, ["a-export.jpg", "a.raf", "folder.jpg"]);
        Ok(())
    }

    #[test]
    fn test_export_asks_anew_about_the_file_right_before_replacing_it() -> Result<(), Box<dyn Error>>
    {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let path = folder.path().join("a-export.jpg");
        std::fs::write(&path, "old")?;
        let place = chosen(path.clone());
        let is_right = || {
            // Another program is quicker.
            let _ = std::fs::write(&path, "theirs, and longer");
            seen(&path) == place.replaces
        };
        let (sensor, existing) = (&open.opened.sensor, Existing::ReplaceIf(&is_right));
        let result = create(sensor, &open.state, &path, existing, &Workers::all());
        let problem = result.err().ok_or("replaced")?;
        assert_eq!(problem.to_string(), CHANGED);
        assert_eq!(std::fs::read(&path)?, b"theirs, and longer");
        assert_eq!(names(&folder)?, ["a-export.jpg", "a.raf"]);
        Ok(())
    }

    #[test]
    fn test_export_with_another_ending_needs_a_free_name() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        for (name, real) in [("b", "b.jpg"), ("b.tif", "b.tif.jpg"), ("b.", "b..jpg")] {
            // The user agreed to replace this one, but not that with the name that it gets.
            let (path, real) = (folder.path().join(name), folder.path().join(real));
            std::fs::write(&path, "mine")?;
            std::fs::write(&real, "mine too")?;
            assert_eq!(open.export(&path), Err(TAKEN.to_owned()), "{name}");
            assert_eq!(std::fs::read(&real)?, b"mine too");
            std::fs::remove_file(&real)?;
            open.export(&path)?;
            assert!(std::fs::read(&real)?.starts_with(b"\xff\xd8"));
            assert_eq!(std::fs::read(&path)?, b"mine");
        }
        // Each of a format's endings is fine, in capitals too.
        for name in ["c.jpeg", "d.JPG"] {
            open.export(&folder.path().join(name))?;
            assert!(names(&folder)?.iter().any(|found| found == name));
        }
        Ok(())
    }

    #[test]
    fn test_export_never_replaces_the_open_photo_under_any_name() -> Result<(), Box<dyn Error>> {
        // A raw file can have any name, even that of an image.
        let (folder, raw) = with_raw("photo.jpg")?;
        let original = std::fs::read(&raw)?;
        let open = Open::new(&raw)?;
        let project = start(&open, &open.state)?;
        let content = std::fs::read(&project)?;
        let in_project = Open::new(&project)?;
        let inner = folder.path().join("inner");
        std::fs::create_dir(&inner)?;
        for (number, (open, file)) in [(&open, &raw), (&in_project, &project)].iter().enumerate() {
            let hard = folder.path().join(format!("hard {number}.jpg"));
            std::fs::hard_link(file, &hard)?;
            let mut others = vec![hard, inner.join("..").join("photo.jpg")];
            let soft = folder.path().join(format!("soft {number}.jpg"));
            if link(file, &soft) {
                others.push(soft);
            } else {
                eprintln!("no symbolic link could be made here");
            }
            // The same file only where the disk ignores the case of letters.
            let capitals = folder.path().join("PHOTO.JPG");
            if capitals.exists() {
                others.push(capitals);
            } else {
                eprintln!("the case of letters matters here");
            }
            for other in others
                .iter()
                .filter(|other| file_id(other).ok() == file_id(file).ok())
            {
                assert_eq!(open.export(other), Err(OPEN.to_owned()), "{other:?}");
                // Nor if the user is not known to have been asked.
                let place = ExportPlace {
                    path: other.clone(),
                    replaces: None,
                };
                assert!(open.photo.export(&open.to(place)).is_err());
            }
        }
        assert!(std::fs::read(&raw)? == original);
        assert!(std::fs::read(&project)? == content);
        Ok(())
    }

    #[test]
    fn test_export_knows_the_raw_file_after_it_was_moved_and_in_its_project()
    -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("photo.raf")?;
        let original = std::fs::read(&raw)?;
        let open = Open::new(&raw)?;
        let Source::Raw { raw: source, .. } = &open.opened.source else {
            return Err("not a raw file".into());
        };
        let project = source.start_project(&open.state, None);
        let project = project.map_err(|error| format!("{error:?}"))?;
        let elsewhere = project.save_elsewhere(&folder.path().join("b.cahun"), &open.state)?;
        let moved = folder.path().join("moved.jpg");
        std::fs::rename(&raw, &moved)?;
        let export = open.to(chosen(moved.clone()));
        for photo in [
            &open.photo,
            &(project as Arc<dyn OpenPhoto>),
            &(elsewhere as _),
        ] {
            assert_eq!(photo.export(&export), Err(OPEN.to_owned()));
        }
        assert!(std::fs::read(&moved)? == original);
        Ok(())
    }

    #[test]
    fn test_export_knows_the_project_after_it_was_saved() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("photo.raf")?;
        let open = Open::new(&raw)?;
        let path = start(&open, &open.state)?;
        let open = Open::new(&path)?;
        let Source::Project { project, .. } = &open.opened.source else {
            return Err("not a project".into());
        };
        // Each save puts another file in its place.
        project
            .save(&State::default(), false)
            .map_err(|error| format!("{error:?}"))?;
        let other = folder.path().join("other.jpg");
        std::fs::hard_link(&path, &other)?;
        assert_eq!(open.export(&other), Err(OPEN.to_owned()));
        Ok(())
    }

    #[test]
    fn test_export_replaces_a_link_and_not_its_target() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let [target, at, nowhere] =
            ["target.jpg", "link.jpg", "nowhere.jpg"].map(|name| folder.path().join(name));
        std::fs::write(&target, "mine")?;
        if !link(&target, &at) || !link(&folder.path().join("missing"), &nowhere) {
            eprintln!("skipped: no symbolic link could be made here");
            return Ok(());
        }
        open.export(&at)?;
        assert_eq!(std::fs::read(&target)?, b"mine");
        assert!(!std::fs::symlink_metadata(&at)?.is_symlink());
        // No dialog asks about one that leads nowhere.
        assert_eq!(open.export(&nowhere), Err(TAKEN.to_owned()));
        assert!(std::fs::symlink_metadata(&nowhere)?.is_symlink());
        Ok(())
    }

    #[test]
    fn test_canceled_export_leaves_nothing_behind() -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let path = folder.path().join("a-export.jpg");
        for is_there in [false, true] {
            if is_there {
                std::fs::write(&path, "old")?;
            }
            let switch = AbandonSwitch::default();
            let mut export = open.to(chosen(path.clone()));
            export.workers = export.workers.abandoned_by(&switch);
            switch.abandon();
            assert!(open.photo.export(&export).is_err());
            assert_eq!(path.exists(), is_there);
        }
        assert_eq!(std::fs::read(&path)?, b"old");
        assert_eq!(names(&folder)?, ["a-export.jpg", "a.raf"]);
        Ok(())
    }

    #[test]
    fn test_export_to_a_folder_that_cannot_be_written_to_changes_nothing()
    -> Result<(), Box<dyn Error>> {
        let (folder, raw) = with_raw("a.raf")?;
        let open = Open::new(&raw)?;
        let missing = folder.path().join("missing").join("a.jpg");
        let problem = open.export(&missing).err().ok_or("exported")?;
        assert!(
            problem.starts_with("the file could not be written: "),
            "{problem}"
        );

        let locked = folder.path().join("locked");
        std::fs::create_dir(&locked)?;
        let old = locked.join("old.jpg");
        std::fs::write(&old, "old")?;
        let writable = std::fs::metadata(&locked)?.permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        std::fs::set_permissions(&locked, read_only)?;
        // An administrator, which some test machines run as, may write there all the same, and so may all on Windows.
        let probe = locked.join("probe");
        let is_refused = std::fs::write(&probe, "").is_err();
        let results =
            [&old, &locked.join("new.jpg")].map(|path| is_refused.then(|| open.export(path)));
        std::fs::set_permissions(&locked, writable)?;
        for result in results.into_iter().flatten() {
            let problem = result.err().ok_or("exported")?;
            assert!(
                problem.starts_with("the file could not be written: "),
                "{problem}"
            );
            assert_eq!(std::fs::read(&old)?, b"old");
            assert_eq!(std::fs::read_dir(&locked)?.count(), 1);
        }
        Ok(())
    }

    #[test]
    fn test_suggested_name_is_the_photos_with_the_formats_ending() {
        for (photo, format, expected) in [
            ("a/DSCF0001.RAF", ExportFormat::Jpeg, "DSCF0001-export.jpg"),
            (
                "DSCF0001-2.cahun",
                ExportFormat::Tiff,
                "DSCF0001-2-export.tif",
            ),
            ("a.b.raf", ExportFormat::Jpeg, "a.b-export.jpg"),
        ] {
            assert_eq!(suggested_name(Path::new(photo), format), expected);
        }
    }
}
