//! The errors of reading a file that holds edits.

use std::fmt;

use thiserror::Error;

use crate::preset::FORMAT_VERSION;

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

/// Why a preset was not saved. What was there is as it was.
#[derive(Debug, Error)]
pub enum PresetSaveError {
    /// The preset would be over the size limit, and could not be read again.
    #[error("with all these edits, it would be larger than 1 MiB, the most a preset may be")]
    TooLarge,
    /// The preset would have more edits than allowed.
    #[error("it would have more than 1,000 edits, the most a preset may have")]
    TooManyEdits,
    /// The name is taken, and nothing there may be replaced.
    #[error("there is already a file with that name")]
    AlreadyExists,
    /// The file there is not the one that may be replaced.
    #[error("the file with that name has changed since it was chosen")]
    Changed,
    /// The system could not write the file.
    #[error("the file could not be written")]
    Write(#[source] std::io::Error),
}

/// Why Cahun's settings cannot be read or written.
#[derive(Debug, Error)]
pub enum SettingsError {
    /// The system could not read the file.
    #[error("the file could not be read")]
    Read(#[source] std::io::Error),
    /// The path leads to a folder or something else that is not a file.
    #[error("it is not a file")]
    NotAFile,
    /// The file is over the size limit.
    #[error("the file is larger than 64 KiB, the most it may be")]
    TooLarge,
    /// The file has these mistakes.
    #[error("{}", list(.0))]
    Mistakes(Vec<Mistake>),
    /// A preset cannot be named in the file, since its name or that of a folder that it is in is not valid Unicode.
    #[error("the preset's path is not valid text")]
    NotText,
    /// The system could not write the file.
    #[error("the file could not be written")]
    Write(#[source] std::io::Error),
}

/// Why a project cannot be read or written.
///
/// None of its messages repeats what the metadata says, which can be private.
#[derive(Debug, Error)]
pub enum ProjectError {
    /// The system could not read the file.
    #[error("the file could not be read")]
    Read(#[source] std::io::Error),
    /// The path leads to a folder or something else that is not a file.
    #[error("it is not a file")]
    NotAFile,
    /// The file is no ZIP archive, or its end is missing.
    #[error("it is not a Cahun project, or its end is missing")]
    NotAProject,
    /// The project has this format version, which this Cahun does not know.
    #[error(
        "it needs a newer Cahun: its format_version is {0}, and this one knows only {FORMAT_VERSION}"
    )]
    NewerFormat(String),
    /// The file contradicts itself, or does not hold what a project must.
    #[error("the project is damaged: {0}")]
    Damaged(String),
    /// The project has more of something than allowed.
    #[error("{0}")]
    TooMuch(&'static str),
    /// The current state has these mistakes: all that were found, in the order of their lines.
    #[error("its edits or settings cannot be used:\n{}", list(.0))]
    Mistakes(Vec<Mistake>),
    /// The current state has mistakes, and no snapshot can keep it as it is, for this reason. So it cannot be opened without
    /// them either.
    #[error(
        "this Cahun cannot use some of its edits or settings, and cannot keep them in a snapshot to go on without them: \
         {why}. What it cannot use:\n{}",
        list(mistakes)
    )]
    CannotKeep {
        /// What is in the way.
        why: &'static str,
        /// All mistakes, in the order of their lines.
        mistakes: Vec<Mistake>,
    },
    /// The system could not write the project.
    #[error("the project could not be written")]
    Write(#[source] std::io::Error),
    /// A new project was to get a name that is taken.
    #[error("there is already a file with that name")]
    AlreadyExists,
    /// The file that it was to replace is not the one that may be replaced.
    #[error("the file with that name has changed since it was chosen")]
    Replaced,
}

/// Why an open project was not saved. Its file is as it was.
#[derive(Debug, Error)]
pub enum SaveError {
    /// Somebody else has changed the file since it was opened or last saved.
    #[error("another program has changed the project's file")]
    Changed,
    /// The file is no longer where it was.
    #[error("the project's file is no longer where it was")]
    Gone,
    /// It could not be read or written.
    #[error(transparent)]
    Failed(#[from] ProjectError),
}

/// Something wrong with a preset or with the state in a project, whatever the photo.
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
pub fn list(mistakes: &[Mistake]) -> String {
    let lines: Vec<String> = mistakes.iter().map(Mistake::to_string).collect();
    lines.join("\n")
}
