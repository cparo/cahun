//! The errors of the window as a whole. Those of opening a photo are shown in it.

use thiserror::Error;

/// Why the window could not be shown.
#[derive(Debug, Error)]
pub enum WindowError {
    /// The system or the graphics processor could not show it.
    #[error("the window cannot be shown: {0}")]
    Unavailable(String),
}
