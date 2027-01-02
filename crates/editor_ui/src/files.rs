//! What the window needs from the program around it to reach files.

use std::fmt::Debug;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use editor_core::sensor::SensorValues;
use editor_core::state::State;

/// The file that the user chooses, once they have. `None` if they choose none.
pub type Choice = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

/// How the window reaches files and the system's dialogs.
pub trait Files: Send + Sync + 'static {
    /// Shows the system's dialog for opening a file. Called on the window's thread, which must not wait for
    /// the answer.
    fn choose_photo(&self) -> Choice;

    /// Shows the system's dialog for where to save a project, which offers the place `suggested` first. The dialog
    /// asks before the user chooses a file that exists. Called like [`Files::choose_photo`].
    fn choose_place(&self, suggested: &Path) -> Choice;

    /// Reads and checks the photo at `path`, without changing it. Called away from the window's thread.
    ///
    /// # Errors
    ///
    /// When it cannot be opened: what is wrong, in plain words for the user.
    fn read_photo(&self, path: &Path) -> Result<Opened, String>;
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
        /// The state that it was saved with.
        state: State,
    },
}

/// A photo from a raw file. Its functions are called away from the window's thread, and its [`Debug`] text must not
/// show metadata.
pub trait RawPhoto: Debug + Send + Sync {
    /// Saves a new project with this state at `place`, which the user has chosen and where it may replace a file.
    /// Without one, it goes beside the raw file, under its name or the next free one, and replaces nothing.
    ///
    /// # Errors
    ///
    /// When there is no new project. Nothing is then left behind.
    fn start_project(
        &self,
        state: &State,
        place: Option<&Path>,
    ) -> Result<Arc<dyn Project>, StartError>;
}

/// An open project. Its functions are called away from the window's thread, one at a time, and its [`Debug`] text
/// must not show metadata.
pub trait Project: Debug + Send + Sync {
    /// Where it is, as the user knows it.
    fn path(&self) -> PathBuf;

    /// Saves it with this state. `may_replace` says to go on even if somebody else has changed or removed the file.
    ///
    /// # Errors
    ///
    /// When it was not saved. The file is then as it was.
    fn save(&self, state: &State, may_replace: bool) -> Result<(), SaveError>;

    /// Saves it with this state at `place`, which the user has chosen and where it may replace a file. Gives the
    /// project there. The file that it had stays as it is.
    ///
    /// # Errors
    ///
    /// When it was not saved: what is wrong, in plain words for the user.
    fn save_elsewhere(&self, place: &Path, state: &State) -> Result<Arc<dyn Project>, String>;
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
