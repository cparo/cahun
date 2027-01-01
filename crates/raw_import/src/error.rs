//! The errors of reading a raw file.

use editor_core::SensorError;
use thiserror::Error;

/// Why a raw file could not be read.
#[derive(Debug, Error)]
pub enum RawError {
    /// The system could not open or read the file.
    #[error("the file could not be read")]
    Read(#[source] std::io::Error),
    /// The path is a folder or some other thing that is not a file.
    #[error("this is not a file")]
    NotAFile,
    /// The file is in a format that is not supported.
    #[error("this is not a Fujifilm raw (RAF) file")]
    NotSupported,
    /// The sensor values are compressed.
    #[error(
        "compressed raw files are not supported yet; set the camera's raw recording to uncompressed"
    )]
    Compressed,
    /// The file comes from a camera whose sensor values cannot be used yet.
    #[error("only raw files of the Fujifilm X-E3 are supported so far")]
    CameraNotSupported,
    /// The file says that its photo is mirrored, which no supported camera does.
    #[error("the photo is recorded as a mirror image, which is not supported")]
    Mirrored,
    /// The file is far bigger than any raw file.
    #[error("the file is too large to be a raw file")]
    TooLarge,
    /// The file's content contradicts itself, or ends too early.
    #[error("the raw file is damaged: {problem} (at byte {position})")]
    Damaged {
        /// What is wrong.
        problem: String,
        /// Where in the file, counted from zero.
        position: usize,
    },
    /// The file describes its sensor values in a way that makes no sense.
    #[error("the raw file is damaged: its description of the sensor values is wrong")]
    Unusable(#[from] SensorError),
}

impl RawError {
    /// A [`RawError::Damaged`].
    pub(crate) fn damaged(problem: impl Into<String>, position: usize) -> Self {
        Self::Damaged {
            problem: problem.into(),
            position,
        }
    }
}
