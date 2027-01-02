//! Cahun, an old-school photo editor. One program serves both uses: editing in a window, and
//! applying a preset to a file from the command line.
//!
//! So far its window can show a raw file, start a project for it, and change the exposure. The command line can turn a
//! raw file, with or without a preset, or a project into an image, and show a raw file's metadata. Modules:
//!
//! - `arguments`: what the command line asks for.
//! - `develop`: turning a raw file or a project into an image file.
//! - `export`: exporting from the window, and which files that may replace.
//! - `metadata_text`: metadata as text for a person to read.
//! - `platform`: connecting the window to the system it runs on.
//! - `window`: opening the window, with the files and dialogs that it needs.

#![forbid(unsafe_code)]

mod arguments;
mod develop;
mod export;
mod metadata_text;
mod platform;
mod window;

use std::io::Write;

use anyhow::{Context, Result};

use arguments::Command;

fn main() -> Result<()> {
    match arguments::parse(lexopt::Parser::from_env())? {
        Command::Develop {
            photo,
            preset,
            output,
            export,
        } => {
            for warning in develop::develop(&photo, preset.as_deref(), &output, &export)? {
                eprintln!("Warning: {warning}");
            }
        }
        Command::Edit(photo) => window::open(photo)?,
        Command::Help => print!("{}", arguments::help()),
        Command::Metadata(path) => {
            let metadata = raw_import::read_metadata(&path)
                .with_context(|| format!("cannot read the metadata of {}", path.display()))?;
            // Standard error, so that personal data does not end up in a script's output unasked.
            std::io::stderr()
                .write_all(metadata_text::format(&metadata).as_bytes())
                .context("cannot print the metadata")?;
        }
    }
    Ok(())
}
