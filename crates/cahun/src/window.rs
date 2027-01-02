//! Opening the window, with the files and dialogs that it needs.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context, Result};
use edit_files::{ProjectError, SavedProject};
use editor_core::export::ExportFormat;
use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;
use editor_core::state::State;
use editor_ui::{
    CheckedPreset, Choice, Export, Files, NewPreset, OpenPhoto, Opened, PlaceChoice, PresetList,
    PresetProblem, PresetSaveError, Project, RawPhoto, SaveError, Source, StartError,
};
use rfd::AsyncFileDialog;

use crate::develop::is_project;
use crate::export;
use crate::platform::{self, Platform};
use crate::presets::{self, PresetFiles};
use crate::replacing::{self, OpenFiles};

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

    fn choose_place(&self, suggested: &Path) -> Choice {
        let chosen = save_dialog(suggested)
            .add_filter("Cahun projects", &[PROJECT_EXTENSION])
            .save_file();
        Box::pin(async move { chosen.await.map(|file| file.path().to_owned()) })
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
            let project = SavedProject::open(path).map_err(words)?;
            return Ok(Opened {
                sensor: Arc::clone(&project.project().sensor),
                source: Source::Project {
                    state: project.project().state.clone(),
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

/// Where to save a project for which the user chose `place`, and whether it may replace a file there. They agreed
/// to that only for the exact name, and never for a file that is no project, such as the raw file.
fn project_place(place: &Path) -> (PathBuf, bool) {
    if is_project(place) {
        return (place.to_owned(), true);
    }
    let mut name = place.as_os_str().to_owned();
    name.push(".");
    name.push(PROJECT_EXTENSION);
    (name.into(), false)
}

/// What was read from a raw file. The file itself is not needed any more.
struct RawFile {
    path: PathBuf,
    /// The same file, which an export must not replace.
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
        place: Option<&Path>,
    ) -> Result<Arc<dyn Project>, StartError> {
        let project = edit_files::Project {
            sensor: Arc::clone(&self.sensor),
            metadata: self.metadata.clone().map_err(StartError::Other)?,
            snapshots: Vec::new(),
            state: state.clone(),
        };
        let result = match place {
            Some(place) => {
                let (place, may_replace) = project_place(place);
                SavedProject::create_at(&place, project, may_replace)
            }
            None => SavedProject::create_beside(&self.path, project),
        };
        match result {
            Ok(project) => Ok(Arc::new(OpenProject::new(project, &self.files))),
            Err(error @ (ProjectError::Write(_) | ProjectError::AlreadyExists)) => {
                Err(StartError::Place(words(error)))
            }
            Err(error) => Err(StartError::Other(words(error))),
        }
    }
}

/// An open project.
#[derive(Debug)]
struct OpenProject {
    /// Kept apart, since the window asks for it and must not wait for a save.
    path: PathBuf,
    /// The raw file that it was started from, if that was in this window.
    origin: OpenFiles,
    saved: Mutex<SavedProject>,
}

impl OpenProject {
    fn new(project: SavedProject, origin: &OpenFiles) -> Self {
        Self {
            path: project.path().to_owned(),
            origin: origin.clone(),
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

    fn save(&self, state: &State, may_replace: bool) -> Result<(), SaveError> {
        let mut project = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        let result = project.save(state, may_replace);
        result.map_err(|error| match error {
            edit_files::SaveError::Changed => SaveError::Changed,
            edit_files::SaveError::Gone => SaveError::Gone,
            edit_files::SaveError::Failed(error) => SaveError::Failed(words(error)),
        })
    }

    fn save_elsewhere(&self, place: &Path, state: &State) -> Result<Arc<dyn Project>, String> {
        let project = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        let (place, may_replace) = project_place(place);
        let project = project.save_elsewhere(&place, state, may_replace);
        let project = project.map_err(words)?;
        Ok(Arc::new(OpenProject::new(project, &self.origin)))
    }

    fn save_preset(&self, preset: &NewPreset) -> Result<(), PresetSaveError> {
        presets::save(&self.origin.and_project(&self.path), preset)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::compose::{Guide, Spiral};
    use test_files::folder::TemporaryFolder;

    use super::*;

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
            Source::Project { project, state } => Ok((project, state)),
            Source::Raw { .. } => Err("not a project".into()),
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
        assert_eq!(project.save(&changed, false), Ok(()));
        assert_eq!(open_project(&place)?.1, changed);

        let other = folder.path().join("other.cahun");
        let elsewhere = project.save_elsewhere(&other, &changed)?;
        assert_eq!(elsewhere.path(), other);
        std::fs::write(&place, "theirs")?;
        assert_eq!(project.save(&changed, false), Err(SaveError::Changed));
        std::fs::remove_file(&place)?;
        assert_eq!(project.save(&changed, false), Err(SaveError::Gone));
        assert_eq!(elsewhere.save(&State::default(), false), Ok(()));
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
            assert_eq!(project.save(&changed, false), Ok(()));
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
        let result = raw.start_project(&State::default(), Some(&missing));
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
            let result = raw.start_project(&State::default(), Some(&path));
            assert_eq!(result.is_ok(), expected, "{result:?}");
            assert!(std::fs::read(&path)? == original);
        }
        assert!(folder.path().join("DSCF0001.RAF.cahun").exists());
        // A project may be replaced.
        let place = folder.path().join("mine.cahun");
        std::fs::write(&place, "old")?;
        assert!(raw.start_project(&State::default(), Some(&place)).is_ok());
        assert!(open_project(&place).is_ok());
        Ok(())
    }
}
