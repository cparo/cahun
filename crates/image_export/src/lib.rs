//! Writes finished images as JPEG files and as 16-bit TIFF files, through [`write_new_file`].
//!
//! - `jpeg_file`: the JPEG format.
//! - `tiff_file`: the TIFF format.
//! - `color_profile`: the color profile that every file holds.
//! - `new_file`: files that appear only once they are complete.
//! - `error`: why an image could not be written.

#![forbid(unsafe_code)]

mod color_profile;
mod error;
mod jpeg_file;
mod new_file;
mod tiff_file;

use std::path::Path;

use editor_core::export::{ExportFormat, ExportSettings};
use editor_core::image::{EncodedSrgb, Image};

pub use error::ExportError;
use new_file::CompleteFile;

/// The endings of file names, without the dot, and the format each stands for.
const ENDINGS: [(&str, ExportFormat); 4] = [
    ("jpg", ExportFormat::Jpeg),
    ("jpeg", ExportFormat::Jpeg),
    ("tif", ExportFormat::Tiff),
    ("tiff", ExportFormat::Tiff),
];

/// The format that the ending of this file name stands for, in capitals or not. `None` if it stands for
/// none that images can be exported in.
pub fn format_from_name(path: &Path) -> Option<ExportFormat> {
    let ending = path.extension()?;
    let found = ENDINGS
        .iter()
        .find(|(known, _)| ending.eq_ignore_ascii_case(known));
    found.map(|(_, format)| *format)
}

/// Writes `image` at `path`, which must not exist yet, in the format that the settings name. Only the
/// settings of that format matter.
///
/// The file is sRGB and says so with a color profile. It holds no other metadata.
///
/// This is where values are first rounded. Any below 0 or above 1 are limited, which changes colors: use
/// [`fit_to_srgb`] first.
///
/// [`fit_to_srgb`]: editor_core::color::fit_to_srgb
///
/// # Errors
///
/// When there is already a file at `path`, the image has too many pixels for the format, or the file cannot
/// be written. No incomplete file is left.
pub fn write_new_file(
    path: &Path,
    image: &Image<EncodedSrgb>,
    settings: &ExportSettings,
) -> Result<(), ExportError> {
    let file = CompleteFile::write(path, |out| match settings.format {
        ExportFormat::Jpeg => jpeg_file::write(out, image, &settings.jpeg),
        ExportFormat::Tiff => tiff_file::write(out, image),
    })?;
    file.put_in_free_place()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use super::*;

    const FORMATS: [ExportFormat; 2] = [ExportFormat::Jpeg, ExportFormat::Tiff];

    fn settings(format: ExportFormat) -> ExportSettings {
        ExportSettings {
            format,
            ..ExportSettings::default()
        }
    }

    #[test]
    fn test_write_new_file_never_replaces_a_file() -> Result<(), Box<dyn Error>> {
        let image = Image::new(1, vec![[0.5; 3]]).ok_or("no image")?;
        for format in FORMATS {
            let folder = TemporaryFolder::new()?;
            let path = folder.path().join("photo");
            write_new_file(&path, &image, &settings(format))?;
            let written = std::fs::read(&path)?;
            assert!(match format {
                ExportFormat::Jpeg => written.starts_with(b"\xff\xd8\xff"),
                ExportFormat::Tiff =>
                    written.starts_with(b"II*\0") || written.starts_with(b"MM\0*"),
            });
            for other in FORMATS {
                let second = write_new_file(&path, &image, &settings(other));
                assert!(matches!(second, Err(ExportError::AlreadyExists)));
                assert_eq!(std::fs::read(&path)?, written);
            }
            assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
        }
        Ok(())
    }

    #[test]
    fn test_write_new_file_leaves_nothing_after_a_failure() -> Result<(), Box<dyn Error>> {
        let image = Image::new(65_536, vec![[0.5; 3]; 65_536]).ok_or("no image")?;
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let result = write_new_file(&path, &image, &settings(ExportFormat::Jpeg));
        assert!(matches!(result, Err(ExportError::TooLarge)));
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 0);
        Ok(())
    }

    #[test]
    fn test_format_from_name_goes_by_the_ending() {
        for (name, format) in [
            ("a.jpg", Some(ExportFormat::Jpeg)),
            ("a b/c.tif.JPEG", Some(ExportFormat::Jpeg)),
            ("a.tif", Some(ExportFormat::Tiff)),
            ("a.TIFF", Some(ExportFormat::Tiff)),
            ("a.png", None),
            ("a.jpg.raf", None),
            ("jpg", None),
            (".jpg", None),
            ("a.", None),
        ] {
            assert_eq!(format_from_name(Path::new(name)), format, "{name}");
        }
    }
}
