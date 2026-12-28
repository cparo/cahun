//! What the command line asks for.

use std::path::PathBuf;

use anyhow::{Result, bail};
use lexopt::prelude::{Long, Short, Value};

/// What `--help` prints.
pub const HELP: &str = "\
Usage: cahun [COMMAND]

Commands:
  metadata FILE   Show everything a raw file records about a photo, on standard error

Options:
  -h, --help      Show this help
";

/// What to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Open the editor.
    Edit,
    /// Show the help.
    Help,
    /// Show one raw file's metadata.
    Metadata(PathBuf),
}

/// Reads the command line.
pub fn parse(mut parser: lexopt::Parser) -> Result<Command> {
    let mut words = Vec::new();
    while let Some(argument) = parser.next()? {
        match argument {
            Short('h') | Long("help") => return Ok(Command::Help),
            Value(word) => words.push(word),
            other => return Err(other.unexpected().into()),
        }
    }
    let mut words = words.into_iter();
    let Some(command) = words.next() else {
        return Ok(Command::Edit);
    };
    if command != "metadata" {
        bail!("there is no command {command:?}; `cahun --help` lists the commands");
    }
    match (words.next(), words.next()) {
        (Some(path), None) => Ok(Command::Metadata(path.into())),
        _ => bail!("`cahun metadata` needs exactly one file"),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    fn parse_words(words: &[&str]) -> Result<Command> {
        parse(lexopt::Parser::from_args(words))
    }

    #[test]
    fn test_parse_reads_each_command() -> Result<(), Box<dyn Error>> {
        assert_eq!(parse_words(&[])?, Command::Edit);
        assert_eq!(parse_words(&["metadata", "--help"])?, Command::Help);
        assert_eq!(
            parse_words(&["metadata", "a b.RAF"])?,
            Command::Metadata("a b.RAF".into())
        );
        assert_eq!(
            parse_words(&["metadata", "--", "-odd.RAF"])?,
            Command::Metadata("-odd.RAF".into())
        );
        Ok(())
    }

    #[test]
    fn test_parse_rejects_mistakes() {
        for words in [
            &["metdata", "a.RAF"][..],
            &["metadata"],
            &["metadata", "a.RAF", "b.RAF"],
            &["--verbose"],
        ] {
            assert!(parse_words(words).is_err(), "{words:?}");
        }
    }
}
