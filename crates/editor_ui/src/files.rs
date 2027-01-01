//! What the window needs from the program around it to reach files.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use editor_core::sensor::SensorValues;

/// The file that the user chooses, once they have. `None` if they choose none.
pub type Choice = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

/// How the window reaches files and the system's dialogs.
pub trait Files: Send + Sync + 'static {
    /// Shows the system's dialog for opening a file. Called on the window's thread, which must not wait for
    /// the answer.
    fn choose_photo(&self) -> Choice;

    /// Reads and checks the photo at `path`, without changing it. Called away from the window's thread.
    ///
    /// # Errors
    ///
    /// When it cannot be opened: what is wrong, in plain words for the user.
    fn read_photo(&self, path: &Path) -> Result<SensorValues, String>;
}
