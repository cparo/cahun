//! The errors of writing an image.

use editor_core::Abandoned;
use thiserror::Error;

/// Why an image could not be written.
#[derive(Debug, Error)]
pub enum ExportError {
    /// There is already something with that name, and it was not to be replaced.
    #[error("there is already a file with that name")]
    AlreadyExists,
    /// The file with that name is not the one that was to be replaced.
    #[error("the file with that name has changed since it was chosen")]
    Changed,
    /// The image has too many pixels for the format.
    #[error("the image is too large for this file format")]
    TooLarge,
    /// The system could not write the file.
    #[error("the file could not be written")]
    Write(#[source] std::io::Error),
    /// The work was abandoned.
    #[error(transparent)]
    Abandoned(#[from] Abandoned),
}
