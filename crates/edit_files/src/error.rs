//! The errors of reading a file that holds edits.

use std::fmt;

use thiserror::Error;

/// Why a preset cannot be used.
#[derive(Debug, Error)]
pub enum PresetError {
    /// The system could not read the file.
    #[error("the file could not be read")]
    Read(#[source] std::io::Error),
    /// The path leads to a folder or something else that is not a file.
    #[error("it is not a file")]
    NotAFile,
    /// The file is over the size limit.
    #[error("the file is larger than 1 MiB, the most a preset may be")]
    TooLarge,
    /// The preset has more edits than allowed.
    #[error("it has more than 1,000 edits, the most a preset may have")]
    TooManyEdits,
    /// The preset has these mistakes: all that were found, in the order of their lines.
    #[error("{}", list(.0))]
    Mistakes(Vec<Mistake>),
}

/// Something wrong with a preset, whatever the photo it is used for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    /// The line it is on, counted from 1.
    pub line: usize,
    /// What is wrong and what is allowed.
    pub problem: String,
}

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

/// The mistakes as one text, each on its own line.
fn list(mistakes: &[Mistake]) -> String {
    let lines: Vec<String> = mistakes.iter().map(Mistake::to_string).collect();
    lines.join("\n")
}
