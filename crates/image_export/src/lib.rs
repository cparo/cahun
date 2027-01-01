//! Writes finished images as files. So far that is 16-bit TIFF, through [`write_tiff`].
//!
//! - `tiff_file`: the TIFF format.
//! - `error`: why an image could not be written.

#![forbid(unsafe_code)]

mod error;
mod tiff_file;

use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::Path;

use editor_core::image::{EncodedSrgb, Image};

pub use error::ExportError;

/// Writes `image` as an uncompressed 16-bit TIFF file at `path`, which must not exist yet.
///
/// This is where values are first rounded. Any below 0 or above 1 are limited, which changes colors: use
/// [`fit_to_srgb`] first.
///
/// [`fit_to_srgb`]: editor_core::color::fit_to_srgb
///
/// # Errors
///
/// When there is already a file at `path`, or it cannot be written. No incomplete file is left.
pub fn write_tiff(path: &Path, image: &Image<EncodedSrgb>) -> Result<(), ExportError> {
    // Fails if anything exists there, so the raw file can never be overwritten.
    let file = File::create_new(path).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => ExportError::AlreadyExists,
        _ => ExportError::Write(error),
    })?;
    let mut out = BufWriter::new(file);
    let result =
        tiff_file::write(&mut out, image).and_then(|()| out.flush().map_err(ExportError::Write));
    if result.is_err() {
        // This call created the file. The error that matters is the first one.
        let _ = std::fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_write_tiff_never_replaces_a_file() -> Result<(), Box<dyn Error>> {
        let path = std::env::temp_dir().join(format!("cahun-export-{}.tif", std::process::id()));
        let image = Image::new(1, vec![[0.5; 3]]).ok_or("no image")?;
        let first = write_tiff(&path, &image);
        let written = std::fs::read(&path)?;
        let second = write_tiff(&path, &image);
        let after = std::fs::read(&path)?;
        std::fs::remove_file(&path)?;
        first?;
        assert!(written.starts_with(b"II*\0") || written.starts_with(b"MM\0*"));
        assert!(matches!(second, Err(ExportError::AlreadyExists)));
        assert_eq!(after, written);
        Ok(())
    }
}
