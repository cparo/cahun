//! What the command line asks for.

use std::ffi::OsStr;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use editor_core::export::{ChromaSubsampling, ExportFormat, ExportSettings, JpegQuality};
use lexopt::prelude::{Long, Short, Value};

/// What `--help` prints.
pub fn help() -> String {
    let quality = JpegQuality::SETTING;
    let ratios = ratios();
    let ratio = ChromaSubsampling::default().name();
    format!(
        "\
Usage: cahun [FILE]
       cahun COMMAND

Without a command, opens the window, with the photo in FILE if there is one.

Commands:
  develop FILE OUTPUT   Turn a raw file or a project (.cahun) into an image: a JPEG if OUTPUT ends in .jpg or
                        .jpeg, or a 16-bit TIFF if it ends in .tif or .tiff
  metadata FILE         Show everything a raw file records about a photo, on standard error

Options for develop:
  --preset PRESET       Apply the edits and export settings in this preset, a .toml file. Not for a project,
                        which has its own

Options for develop with a JPEG, used instead of the preset's or project's settings:
  --quality NUMBER      How close to the image the file is: {quality} (default {default})
  --chroma-subsampling RATIO
                        How much detail colors keep: {ratios} (default {ratio})

Other options:
  -h, --help            Show this help
",
        default = quality.default
    )
}

/// The choices for `--chroma-subsampling`, for a message.
fn ratios() -> String {
    ChromaSubsampling::ALL
        .map(ChromaSubsampling::name)
        .join(", ")
}

/// What to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Turn a raw file or a project into an image file.
    Develop {
        /// The raw file or project.
        photo: PathBuf,
        /// The preset to apply, if any.
        preset: Option<PathBuf>,
        /// The image file to create.
        output: PathBuf,
        /// What was said about that file.
        export: ExportOptions,
    },
    /// Open the window, with this photo if there is one.
    Edit(Option<PathBuf>),
    /// Show the help.
    Help,
    /// Show one raw file's metadata.
    Metadata(PathBuf),
}

/// What the command line says about the image file to create.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportOptions {
    /// The format, from the file's name.
    pub format: ExportFormat,
    /// The JPEG quality, if it was given.
    pub quality: Option<JpegQuality>,
    /// The JPEG chroma subsampling, if it was given.
    pub chroma_subsampling: Option<ChromaSubsampling>,
}

impl ExportOptions {
    /// These settings with everything that the command line says replaced.
    pub fn apply_to(&self, mut settings: ExportSettings) -> ExportSettings {
        settings.format = self.format;
        settings.jpeg.quality = self.quality.unwrap_or(settings.jpeg.quality);
        settings.jpeg.chroma_subsampling = self
            .chroma_subsampling
            .unwrap_or(settings.jpeg.chroma_subsampling);
        settings
    }
}

/// Reads the command line.
pub fn parse(mut parser: lexopt::Parser) -> Result<Command> {
    let mut words = Vec::new();
    let mut preset: Option<PathBuf> = None;
    let mut export = ExportOptions::default();
    // The first option given that only `develop` takes.
    let mut develop_option: Option<&str> = None;
    while let Some(argument) = parser.next()? {
        match argument {
            Short('h') | Long("help") => return Ok(Command::Help),
            Long("preset") => {
                let path = parser.value()?;
                if preset.replace(path.into()).is_some() {
                    bail!("only one --preset can be applied");
                }
                develop_option.get_or_insert("--preset");
            }
            Long("quality") => {
                if export
                    .quality
                    .replace(to_quality(&parser.value()?)?)
                    .is_some()
                {
                    bail!("--quality can only be given once");
                }
                develop_option.get_or_insert("--quality");
            }
            Long("chroma-subsampling") => {
                let choice = to_chroma_subsampling(&parser.value()?)?;
                if export.chroma_subsampling.replace(choice).is_some() {
                    bail!("--chroma-subsampling can only be given once");
                }
                develop_option.get_or_insert("--chroma-subsampling");
            }
            Value(word) => words.push(word),
            other => return Err(other.unexpected().into()),
        }
    }
    let mut words = words.into_iter();
    let command = words.next();
    if let Some(option) = develop_option
        && command.as_deref() != Some(OsStr::new("develop"))
    {
        bail!("{option} can only be used with `cahun develop`");
    }
    let Some(command) = command else {
        return Ok(Command::Edit(None));
    };
    let files: Vec<PathBuf> = words.map(PathBuf::from).collect();
    match command.to_str() {
        Some("develop") => {
            let Ok([photo, output]) = <[PathBuf; 2]>::try_from(files) else {
                bail!(
                    "`cahun develop` needs a raw file or project, and the name of the image to create"
                );
            };
            export.format = image_export::format_from_name(&output).context(
                "the name of the image to create must end in .jpg, .jpeg, .tif or .tiff",
            )?;
            let has_jpeg_option = export.quality.is_some() || export.chroma_subsampling.is_some();
            if has_jpeg_option && export.format != ExportFormat::Jpeg {
                bail!("--quality and --chroma-subsampling can only be used when creating a JPEG");
            }
            Ok(Command::Develop {
                photo,
                preset,
                output,
                export,
            })
        }
        Some("metadata") => match <[PathBuf; 1]>::try_from(files) {
            Ok([path]) => Ok(Command::Metadata(path)),
            Err(_) => bail!("`cahun metadata` needs exactly one file"),
        },
        _ => {
            let photo = PathBuf::from(&command);
            if !files.is_empty() {
                if photo.exists() {
                    bail!("only one file can be opened at a time");
                }
                bail!("there is no command {command:?}; `cahun --help` lists the commands");
            }
            if !photo.exists() {
                bail!(
                    "{command:?} is neither a file nor a command; `cahun --help` lists the commands"
                );
            }
            Ok(Command::Edit(Some(photo)))
        }
    }
}

/// Reads the value of `--quality`.
fn to_quality(value: &OsStr) -> Result<JpegQuality> {
    let number = value.to_str().and_then(|text| text.parse().ok());
    number.and_then(JpegQuality::new).with_context(|| {
        let allowed = JpegQuality::SETTING;
        format!("--quality is {value:?}, but must be {allowed}")
    })
}

/// Reads the value of `--chroma-subsampling`.
fn to_chroma_subsampling(value: &OsStr) -> Result<ChromaSubsampling> {
    let mut choices = ChromaSubsampling::ALL.into_iter();
    choices
        .find(|choice| value == choice.name())
        .with_context(|| {
            let allowed = ratios();
            format!("--chroma-subsampling is {value:?}, but must be one of {allowed}")
        })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use editor_core::export::JpegSettings;

    use super::*;

    fn parse_words(words: &[&str]) -> Result<Command> {
        parse(lexopt::Parser::from_args(words))
    }

    #[test]
    fn test_parse_opens_a_file_in_the_window() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let photo = folder.path().join("photo.raf");
        std::fs::write(&photo, "")?;
        let name = photo.to_str().ok_or("not text")?;
        assert_eq!(parse_words(&[name])?, Command::Edit(Some(photo.clone())));
        let several = parse_words(&[name, name]).err().ok_or("accepted")?;
        assert_eq!(several.to_string(), "only one file can be opened at a time");
        let missing = parse_words(&["devlop"]).err().ok_or("accepted")?;
        let message = missing.to_string();
        assert!(
            message.contains("neither a file nor a command"),
            "{message}"
        );
        assert!(message.contains("`cahun --help`"), "{message}");
        Ok(())
    }

    #[test]
    fn test_parse_reads_each_command() -> Result<(), Box<dyn Error>> {
        assert_eq!(parse_words(&[])?, Command::Edit(None));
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
        for (output, format) in [
            ("b.tif", ExportFormat::Tiff),
            ("c d/b.TIFF", ExportFormat::Tiff),
            ("b.jpg", ExportFormat::Jpeg),
            ("b.Jpeg", ExportFormat::Jpeg),
        ] {
            let expected = Command::Develop {
                photo: "a.RAF".into(),
                preset: None,
                output: output.into(),
                export: ExportOptions {
                    format,
                    ..ExportOptions::default()
                },
            };
            assert_eq!(parse_words(&["develop", "a.RAF", output])?, expected);
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_a_preset() -> Result<(), Box<dyn Error>> {
        let expected = Command::Develop {
            photo: "a.RAF".into(),
            preset: Some("soft.toml".into()),
            output: "b.tif".into(),
            export: ExportOptions {
                format: ExportFormat::Tiff,
                ..ExportOptions::default()
            },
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
    fn test_parse_reads_the_jpeg_options() -> Result<(), Box<dyn Error>> {
        let export = |options: &[&str]| -> Result<ExportOptions, Box<dyn Error>> {
            match parse_words(&[&["develop", "a.RAF", "b.jpg"], options].concat())? {
                Command::Develop { export, .. } => Ok(export),
                other => Err(format!("{other:?}").into()),
            }
        };
        assert_eq!(export(&[])?, ExportOptions::default());
        for quality in [1, 80, 100] {
            let expected = ExportOptions {
                quality: JpegQuality::new(quality),
                ..ExportOptions::default()
            };
            assert_eq!(export(&["--quality", &quality.to_string()])?, expected);
        }
        for choice in ChromaSubsampling::ALL {
            let expected = ExportOptions {
                chroma_subsampling: Some(choice),
                ..ExportOptions::default()
            };
            let option = format!("--chroma-subsampling={}", choice.name());
            assert_eq!(export(&[&option])?, expected);
        }
        let both = export(&["--chroma-subsampling", "4:2:0", "--quality=7"])?;
        assert!(both.quality.is_some() && both.chroma_subsampling.is_some());
        Ok(())
    }

    #[test]
    fn test_parse_rejects_mistakes_in_the_jpeg_options() -> Result<(), Box<dyn Error>> {
        let quality =
            ["0", "101", "256", "-1", "9.5", "high", ""].map(|value| ("--quality", value));
        let ratio = ["4:4:0", "444", ""].map(|value| ("--chroma-subsampling", value));
        for (option, value) in quality.into_iter().chain(ratio) {
            let words = ["develop", "a.RAF", "b.jpg", &format!("{option}={value}")];
            let error = parse_words(&words).err().ok_or("no error")?.to_string();
            assert!(
                error.starts_with(&format!("{option} is {value:?}, but must be ")),
                "{error}"
            );
        }
        for words in [
            &["develop", "a.RAF", "b.tif", "--quality", "95"][..],
            &[
                "develop",
                "a.RAF",
                "b.tiff",
                "--chroma-subsampling",
                "4:4:4",
            ],
            &[
                "develop",
                "a.RAF",
                "b.jpg",
                "--quality",
                "95",
                "--quality",
                "95",
            ],
            &["develop", "a.RAF", "b.jpg", "--quality"],
            &["metadata", "a.RAF", "--quality", "95"],
            &["--chroma-subsampling", "4:4:4"],
        ] {
            assert!(parse_words(words).is_err(), "{words:?}");
        }
        Ok(())
    }

    #[test]
    fn test_apply_to_replaces_only_what_was_given() {
        let preset = ExportSettings {
            format: ExportFormat::Tiff,
            jpeg: JpegSettings {
                quality: JpegQuality::new(60).unwrap_or_default(),
                chroma_subsampling: ChromaSubsampling::Ratio420,
            },
        };
        let mut options = ExportOptions::default();
        let mut expected = preset;
        expected.format = ExportFormat::Jpeg;
        assert_eq!(options.apply_to(preset), expected);
        options.quality = JpegQuality::new(80);
        expected.jpeg.quality = JpegQuality::new(80).unwrap_or_default();
        assert_eq!(options.apply_to(preset), expected);
        options.chroma_subsampling = Some(ChromaSubsampling::Ratio422);
        expected.jpeg.chroma_subsampling = ChromaSubsampling::Ratio422;
        assert_eq!(options.apply_to(preset), expected);
    }

    #[test]
    fn test_help_gives_the_ranges_and_defaults() {
        let help = help();
        for text in [
            "a whole number from 1 to 100 (default 95)",
            "4:4:4, 4:2:2, 4:2:0, 4:1:1 (default 4:4:4)",
        ] {
            assert!(help.contains(text), "{help}");
        }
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
            &["develop", "a.RAF", "b.png"],
            &["develop", "a.RAF", "b"],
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
