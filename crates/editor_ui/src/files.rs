//! What the window needs from the program around it to reach files.

use std::fmt::Debug;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::SystemTime;

use editor_core::export::ExportFormat;
use editor_core::sensor::SensorValues;
use editor_core::snapshot::{LocalTime, Snapshot, Snapshots};
use editor_core::state::State;
use editor_core::workers::Workers;

/// The file that the user chooses, once they have. `None` if they choose none.
pub type Choice = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

/// The place that the user chooses for a new file, once they have. `None` if they choose none.
pub type PlaceChoice = Pin<Box<dyn Future<Output = Option<ChosenPlace>> + Send>>;

/// How the window reaches files and the system's dialogs.
pub trait Files: Send + Sync + 'static {
    /// Shows the system's dialog for opening a file. Called on the window's thread, which must not wait for
    /// the answer.
    fn choose_photo(&self) -> Choice;

    /// Shows the system's dialog for where to save a project, which offers the place `suggested` first. The dialog
    /// asks before the user chooses a file that exists. Called like [`Files::choose_photo`].
    fn choose_place(&self, suggested: &Path) -> PlaceChoice;

    /// Shows the system's dialog for where to export the photo that was opened from `photo`, in this format. It offers a
    /// name made from the photo's, in the same folder. The dialog asks before the user chooses a file that exists.
    /// Called like [`Files::choose_photo`].
    fn choose_export(&self, photo: &Path, format: ExportFormat) -> PlaceChoice;

    /// Reads and checks the photo at `path`, without changing it. Called away from the window's thread.
    ///
    /// # Errors
    ///
    /// When it cannot be opened: what is wrong, in plain words for the user.
    fn read_photo(&self, path: &Path) -> Result<Opened, String>;

    /// Shows the system's dialog for choosing a preset, which can be any file. `is_in_folder` says to start in the presets
    /// folder. Called like [`Files::choose_photo`].
    fn choose_preset(&self, is_in_folder: bool) -> Choice;

    /// Shows the system's dialog for where to save a preset made from the project at `project`. It offers the presets
    /// folder, which is created if there is none. On a system without one, it offers the project's folder. The dialog
    /// asks before the user chooses a file that exists. Called like [`Files::choose_photo`].
    fn choose_preset_place(&self, project: &Path) -> PlaceChoice;

    /// The presets in the presets folder. Called away from the window's thread, like all that follow.
    ///
    /// # Errors
    ///
    /// When the folder cannot be read: what is wrong, in plain words for the user.
    fn list_presets(&self) -> Result<PresetList, String>;

    /// Reads and checks the preset at `path`, without changing it.
    ///
    /// # Errors
    ///
    /// When no part of it can be used.
    fn read_preset(&self, path: &Path) -> Result<CheckedPreset, PresetProblem>;

    /// The preset that was used last, also before the program was started. `None` if that was none.
    ///
    /// # Errors
    ///
    /// When that is not known any more: what is wrong, in plain words for the user.
    fn last_preset(&self) -> Result<Option<PathBuf>, String>;

    /// Keeps which preset was used last.
    ///
    /// # Errors
    ///
    /// When that is not possible: what is wrong, in plain words for the user.
    fn remember_preset(&self, preset: Option<&Path>) -> Result<(), String>;

    /// Shows the presets folder in the system's file manager, and creates it if there is none.
    ///
    /// # Errors
    ///
    /// When that is not possible: what is wrong, in plain words for the user.
    fn show_presets_folder(&self) -> Result<(), String>;

    /// What the clocks show now where the user is.
    fn local_time(&self) -> LocalTime;
}

/// The file of a preset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetFile {
    /// Where it is.
    pub path: PathBuf,
    /// What to call it, for the user to read.
    pub name: String,
}

/// The presets in the presets folder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PresetList {
    /// Their files, in the order to show them.
    pub files: Vec<PresetFile>,
    /// Whether some were left out, since there are too many.
    pub is_cut: bool,
}

/// A preset that was read, without what is faulty in it.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedPreset {
    /// Its file.
    pub file: PresetFile,
    /// What it gives a photo.
    pub state: State,
    /// What is faulty, each in words for the user. Unless this is empty, the user has to agree first.
    pub mistakes: Vec<String>,
}

/// Why no part of a preset can be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetProblem {
    /// There is no such file any more.
    Gone,
    /// What is wrong, in plain words for the user.
    Unusable(String),
}

/// A photo that was read.
#[derive(Debug, Clone)]
pub struct Opened {
    /// What the camera's sensor recorded.
    pub sensor: Arc<SensorValues>,
    /// What kind of file it came from.
    pub source: Source,
}

/// What kind of file a photo came from.
#[derive(Debug, Clone)]
pub enum Source {
    /// A raw file, which can only be looked at until a project is started.
    Raw {
        /// The way to start one.
        raw: Arc<dyn RawPhoto>,
        /// The project that the raw file already has, if any.
        project: Option<PathBuf>,
    },
    /// A project.
    Project {
        /// The way to save it.
        project: Arc<dyn Project>,
        /// The state that it was saved with, without what is faulty in it.
        state: State,
        /// The snapshots in it.
        snapshots: Snapshots,
        /// What is faulty in that state, if anything.
        faults: Option<Arc<ProjectFaults>>,
    },
}

/// What is faulty in the edits and settings of a project or a snapshot. The user has to agree before any other state is used
/// in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Faults {
    /// Each mistake in words for the user. There is at least one.
    pub mistakes: Vec<String>,
    /// What using current versions gives, if a faulty edit has one.
    pub updated: Option<UpdatedState>,
}

/// A state in which current versions took the place of those that are no longer supported.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatedState {
    /// The state.
    pub state: State,
    /// Whether nothing had to be left out all the same.
    pub is_whole: bool,
}

/// What is faulty in the state of a project that was read.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectFaults {
    /// The mistakes, and what can be done about them.
    pub faults: Faults,
    /// The state as the file has it, word for word. A snapshot has to keep it before anything else is saved, and there is
    /// room for that.
    pub text: Arc<str>,
    /// When it was read.
    pub time: LocalTime,
}

/// Where to put a project, an export or a preset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenPlace {
    /// The place that the user chose.
    pub path: PathBuf,
    /// The file that was there when the dialog closed, and that the user thus agreed to replace. No other may be
    /// replaced. `None` if there was none.
    pub replaces: Option<SeenFile>,
}

/// What a file looked like, to tell whether it is still the same and has the same content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenFile {
    /// Tells the file from every other on this computer, whatever its name.
    pub id: (u64, u64),
    /// How many bytes it had.
    pub length: u64,
    /// When its content last changed, if the system knows.
    pub modified: Option<SystemTime>,
}

/// An export to make. It has all that it needs, so that what the user does meanwhile does not change it.
#[derive(Debug, Clone)]
pub struct Export {
    /// What the camera's sensor recorded.
    pub sensor: Arc<SensorValues>,
    /// The edits and the export settings.
    pub state: State,
    /// Where it goes.
    pub place: ChosenPlace,
    /// The threads that it may use, with the switch that abandons it.
    pub workers: Workers,
}

/// A preset to save. It has all that it needs, so that what the user does meanwhile does not change it.
#[derive(Debug, Clone)]
pub struct NewPreset {
    /// What the camera's sensor recorded for the photo that it is made from.
    pub sensor: Arc<SensorValues>,
    /// The settings and edits. Those that are skipped are not for the preset.
    pub state: State,
    /// Where it goes.
    pub place: ChosenPlace,
    /// Whether the user agreed to lose the comments in the file that it replaces.
    pub may_lose_comments: bool,
}

/// Why a preset was not saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetSaveError {
    /// The file that it replaces has comments, and the user has not agreed to lose them.
    LosesComments,
    /// The same, but nobody can tell whether that file has any.
    MayLoseComments,
    /// What is wrong, in plain words for the user.
    Failed(String),
}

/// A photo that is open, and its files.
pub trait OpenPhoto: Debug + Send + Sync {
    /// Creates the image file of this export, which was made from this photo. Called away from the window's thread, also
    /// while the photo is saved.
    ///
    /// # Errors
    ///
    /// When there is no new image: what is wrong, in plain words for the user. What was there is then as it was, and
    /// nothing is left behind. That goes for an export that was abandoned too. A file that the photo itself is in is
    /// never replaced.
    fn export(&self, export: &Export) -> Result<(), String>;
}

/// A photo from a raw file. Its functions are called away from the window's thread, and its [`Debug`] text must not
/// show metadata.
pub trait RawPhoto: OpenPhoto {
    /// Saves a new project with this state at `place`, which the user has chosen. The raw file is never replaced.
    /// Without a place, it goes beside the raw file, under its name or the next free one, and replaces nothing.
    ///
    /// # Errors
    ///
    /// When there is no new project. Nothing is then left behind.
    fn start_project(
        &self,
        state: &State,
        place: Option<&ChosenPlace>,
    ) -> Result<Arc<dyn Project>, StartError>;
}

/// An open project. Its functions are called away from the window's thread, one at a time, and its [`Debug`] text
/// must not show metadata.
pub trait Project: OpenPhoto {
    /// Where it is, as the user knows it.
    fn path(&self) -> PathBuf;

    /// Saves it with this state and these snapshots. `may_replace` says to go on even if somebody else has changed or removed the file.
    ///
    /// # Errors
    ///
    /// When it was not saved. The file is then as it was.
    fn save(
        &self,
        state: &State,
        snapshots: &Snapshots,
        may_replace: bool,
    ) -> Result<(), SaveError>;

    /// Saves it with this state and these snapshots at `place`, which the user has chosen. Gives the project there. The file
    /// that it had stays as it is, and the raw file is never replaced. If `place` is the project's own file, this is an
    /// ordinary save, and gives `None`.
    ///
    /// # Errors
    ///
    /// When it was not saved. What was there is then as it was, and nothing is left behind.
    fn save_elsewhere(
        &self,
        place: &ChosenPlace,
        state: &State,
        snapshots: &Snapshots,
    ) -> Result<Option<Arc<dyn Project>>, SaveError>;

    /// Reads the state that a snapshot of this project keeps, and compares it with that of the project. Like
    /// [`save_preset`](Self::save_preset), this is called also while the project is saved.
    ///
    /// # Errors
    ///
    /// When no part of the state can be used: what is wrong, in plain words for the user.
    fn read_snapshot(&self, wanted: &WantedSnapshot) -> Result<ReadSnapshot, String>;

    /// Saves this preset, which was made from this project. This is called also while the project is saved.
    ///
    /// # Errors
    ///
    /// When it was not saved. What was there is then as it was, and nothing is left behind. A file that the photo itself
    /// is in is never replaced.
    fn save_preset(&self, preset: &NewPreset) -> Result<(), PresetSaveError>;
}

/// A snapshot to read, and what to compare it with.
#[derive(Debug, Clone)]
pub struct WantedSnapshot {
    /// The snapshot.
    pub snapshot: Snapshot,
    /// The state that the project has now.
    pub current: State,
    /// All snapshots of the project.
    pub snapshots: Snapshots,
}

/// A snapshot that was read.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadSnapshot {
    /// The state that it keeps, without what is faulty in it.
    pub state: State,
    /// What is faulty in it, if anything.
    pub faults: Option<Faults>,
    /// Whether that is exactly the state that the project has now.
    pub is_current: bool,
    /// Whether any snapshot keeps exactly the state that the project has now.
    pub is_current_kept: bool,
}

/// Why no project was started, in plain words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// It cannot be written there, so another place may help.
    Place(String),
    /// Something else is wrong.
    Other(String),
}

/// Why a project was not saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// Somebody else has changed the file.
    Changed,
    /// The file is no longer there.
    Gone,
    /// What is wrong, in plain words for the user.
    Failed(String),
}
