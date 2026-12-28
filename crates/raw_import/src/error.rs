//! The errors of reading a raw file.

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
