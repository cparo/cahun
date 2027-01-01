//! What the command line asks for.

use std::ffi::OsStr;
use std::path::PathBuf;

use anyhow::{Result, bail};
use lexopt::prelude::{Long, Short, Value};

/// What `--help` prints.
pub const HELP: &str = "\
Usage: cahun [COMMAND]

Commands:
  develop FILE OUTPUT   Turn a raw file into a 16-bit TIFF image; OUTPUT must end in .tif or .tiff
  metadata FILE         Show everything a raw file records about a photo, on standard error

Options:
  --preset PRESET       For develop: apply the edits in this preset, a .toml file
  -h, --help            Show this help
";

/// What to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Turn a raw file into an image file.
    Develop {
        /// The raw file.
        raw: PathBuf,
        /// The preset to apply, if any.
        preset: Option<PathBuf>,
        /// The TIFF file to create.
        output: PathBuf,
    },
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
    let mut preset: Option<PathBuf> = None;
    while let Some(argument) = parser.next()? {
        match argument {
            Short('h') | Long("help") => return Ok(Command::Help),
            Long("preset") => {
                let path = parser.value()?;
                if preset.replace(path.into()).is_some() {
                    bail!("only one --preset can be applied");
                }
            }
            Value(word) => words.push(word),
            other => return Err(other.unexpected().into()),
        }
    }
    let mut words = words.into_iter();
    let command = words.next();
    if preset.is_some() && command.as_deref() != Some(OsStr::new("develop")) {
        bail!("--preset can only be used with `cahun develop`");
    }
    let Some(command) = command else {
        return Ok(Command::Edit);
    };
    let files: Vec<PathBuf> = words.map(PathBuf::from).collect();
    match command.to_str() {
        Some("develop") => {
            let Ok([raw, output]) = <[PathBuf; 2]>::try_from(files) else {
                bail!("`cahun develop` needs a raw file and the name of the image to create");
            };
            let is_tiff = output.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case("tif") || extension.eq_ignore_ascii_case("tiff")
            });
            if !is_tiff {
                bail!("the name of the image to create must end in .tif or .tiff");
            }
            Ok(Command::Develop {
                raw,
                preset,
                output,
            })
        }
        Some("metadata") => match <[PathBuf; 1]>::try_from(files) {
            Ok([path]) => Ok(Command::Metadata(path)),
            Err(_) => bail!("`cahun metadata` needs exactly one file"),
        },
        _ => bail!("there is no command {command:?}; `cahun --help` lists the commands"),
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
    fn test_parse_reads_develop() -> Result<(), Box<dyn Error>> {
        for output in ["b.tif", "c d/b.TIFF"] {
            let expected = Command::Develop {
                raw: "a.RAF".into(),
                preset: None,
                output: output.into(),
            };
            assert_eq!(parse_words(&["develop", "a.RAF", output])?, expected);
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_a_preset() -> Result<(), Box<dyn Error>> {
        let expected = Command::Develop {
            raw: "a.RAF".into(),
            preset: Some("soft.toml".into()),
            output: "b.tif".into(),
        };
        for words in [
            ["develop", "--preset", "soft.toml", "a.RAF", "b.tif"],
            ["develop", "a.RAF", "b.tif", "--preset", "soft.toml"],
        ] {
            assert_eq!(parse_words(&words)?, expected);
        }
        Ok(())
    }

    #[test]
    fn test_parse_rejects_mistakes_in_presets() {
        for words in [
            &["develop", "a.RAF", "b.tif", "--preset"][..],
            &[
                "develop", "--preset", "a", "--preset", "b", "a.RAF", "b.tif",
            ],
            &["metadata", "--preset", "a", "a.RAF"],
            &["--preset", "a"],
        ] {
            assert!(parse_words(words).is_err(), "{words:?}");
        }
    }

    #[test]
    fn test_parse_rejects_mistakes_in_develop() {
        for words in [
            &["develop"][..],
            &["develop", "a.RAF"],
            &["develop", "a.RAF", "b.jpg"],
            &["develop", "a.RAF", "tif"],
            &["develop", "a.RAF", "b.tif", "c.tif"],
        ] {
            assert!(parse_words(words).is_err(), "{words:?}");
        }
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
