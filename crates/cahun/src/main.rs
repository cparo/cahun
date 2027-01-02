//! Cahun, an old-school photo editor. One program serves both uses: editing in a window, and
//! applying a preset to a file from the command line.
//!
//! So far its window can show a raw file with a preset, start a project for it, edit that, take snapshots of it, export it
//! and save a preset made from it. The command line can turn a
//! raw file, with or without a preset, or a project into an image, and show a raw file's metadata. Modules:
//!
//! - `arguments`: what the command line asks for.
//! - `clock`: what time it is where the user is.
//! - `develop`: turning a raw file or a project into an image file.
//! - `export`: exporting from the window.
//! - `metadata_text`: metadata as text for a person to read.
//! - `platform`: connecting the window to the system it runs on.
//! - `presets`: the presets and settings that the window uses, and where they are.
//! - `replacing`: which files an export, a preset or a project may replace.
//! - `window`: opening the window, with the files and dialogs that it needs.

#![forbid(unsafe_code)]

mod arguments;
mod clock;
mod develop;
mod export;
mod metadata_text;
mod platform;
mod presets;
mod replacing;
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
            for note in develop::develop(&photo, preset.as_deref(), &output, &export)? {
                eprintln!("Warning: {note}");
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
