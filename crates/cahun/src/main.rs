//! Cahun, an old-school photo editor. One program serves both uses: editing in a window, and
//! applying a preset to a file from the command line.
//!
//! So far it can turn a raw file into an image without any edits, and show its metadata. Modules:
//!
//! - `arguments`: what the command line asks for.
//! - `metadata_text`: metadata as text for a person to read.

#![forbid(unsafe_code)]

mod arguments;
mod metadata_text;

use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};

use arguments::Command;
use editor_core::color::{encode_srgb, fit_to_srgb};

fn main() -> Result<()> {
    match arguments::parse(lexopt::Parser::from_env())? {
        Command::Develop { raw, output } => develop(&raw, &output)?,
        Command::Edit => println!("Cahun cannot edit photographs yet."),
        Command::Help => print!("{}", arguments::HELP),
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

/// Turns the raw file at `raw` into a TIFF file at `output`, which must not exist yet.
fn develop(raw: &Path, output: &Path) -> Result<()> {
    let sensor = raw_import::read_sensor_values(raw)
        .with_context(|| format!("cannot develop {}", raw.display()))?;
    let image = encode_srgb(fit_to_srgb(editor_core::develop::develop(&sensor)));
    image_export::write_tiff(output, &image)
        .with_context(|| format!("cannot create {}", output.display()))
}
