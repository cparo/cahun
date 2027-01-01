//! The errors of writing an image.

use thiserror::Error;

/// Why an image could not be written.
#[derive(Debug, Error)]
pub enum ExportError {
    /// There is already something with that name. Exports never replace it.
    #[error("there is already a file with that name")]
    AlreadyExists,
    /// The image has too many pixels for the format.
    #[error("the image is too large for this file format")]
    TooLarge,
    /// The system could not write the file.
    #[error("the file could not be written")]
    Write(#[source] std::io::Error),
}
