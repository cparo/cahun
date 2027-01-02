//! The errors of the window as a whole, and of measuring its previews. Those of opening a photo are shown in it.

use editor_core::{Abandoned, EditError};
use thiserror::Error;

/// Why the window could not be shown.
#[derive(Debug, Error)]
pub enum WindowError {
    /// The system or the graphics processor could not show it.
    #[error("the window cannot be shown: {0}")]
    Unavailable(String),
}

/// Why previews could not be measured.
#[derive(Debug, Error)]
pub enum MeasureError {
    /// A setting was given a value that it may not have.
    #[error(transparent)]
    Setting(#[from] EditError),
    /// A preview was abandoned.
    #[error(transparent)]
    Abandoned(#[from] Abandoned),
    /// No preview was made where one should be.
    #[error("there is no preview to measure")]
    NoPreview,
}
