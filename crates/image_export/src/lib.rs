//! Writes finished images as JPEG files and as 16-bit TIFF files, through [`write_file`].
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
use editor_core::workers::Workers;

pub use error::ExportError;
use new_file::CompleteFile;

/// The endings of file names, without the dot, and the format each stands for.
const ENDINGS: [(&str, ExportFormat); 4] = [
    ("jpg", ExportFormat::Jpeg),
    ("jpeg", ExportFormat::Jpeg),
    ("tif", ExportFormat::Tiff),
    ("tiff", ExportFormat::Tiff),
];

/// The endings of the files of this format, without the dot, the usual one first.
pub fn endings(format: ExportFormat) -> Vec<&'static str> {
    let of_format = ENDINGS.iter().filter(|(_, known)| *known == format);
    of_format.map(|(ending, _)| *ending).collect()
}

/// The format that the ending of this file name stands for, in capitals or not. `None` if it stands for
/// none that images can be exported in.
pub fn format_from_name(path: &Path) -> Option<ExportFormat> {
    let ending = path.extension()?;
    let found = ENDINGS
        .iter()
        .find(|(known, _)| ending.eq_ignore_ascii_case(known));
    found.map(|(_, format)| *format)
}

/// Writes `image` at `path`, which must not exist yet, like [`write_file`].
///
/// # Errors
///
/// Those of [`write_file`].
pub fn write_new_file(
    path: &Path,
    image: &Image<EncodedSrgb>,
    settings: &ExportSettings,
) -> Result<(), ExportError> {
    write_file(path, image, settings, Existing::Keep, &Workers::all())
}

/// What to do about a file that already has the name.
#[derive(Clone, Copy)]
pub enum Existing<'a> {
    /// Leave it, and write nothing.
    Keep,
    /// Replace it if this says that it is the right one, which is asked right before. A link is replaced itself, and not
    /// what it points to.
    ReplaceIf(&'a dyn Fn() -> bool),
}

/// Writes `image` at `path`, in the format that the settings name. Only the settings of that format matter.
///
/// The file is sRGB and says so with a color profile. It holds no other metadata.
///
/// This is where values are first rounded. Any below 0 or above 1 are limited, which changes colors: use
/// [`fit_to_srgb`] first.
///
/// All of it is done on the calling thread. `workers` only says whether it may go on.
///
/// [`fit_to_srgb`]: editor_core::color::fit_to_srgb
///
/// # Errors
///
/// When there is a file at `path` that must stay, the image has too many pixels for the format, the file cannot be
/// written, or the work was abandoned. What was there is then as it was, and no incomplete file is left.
pub fn write_file(
    path: &Path,
    image: &Image<EncodedSrgb>,
    settings: &ExportSettings,
    existing: Existing<'_>,
    workers: &Workers,
) -> Result<(), ExportError> {
    let file = CompleteFile::write(path, workers, |out| match settings.format {
        ExportFormat::Jpeg => jpeg_file::write(out, image, &settings.jpeg),
        ExportFormat::Tiff => tiff_file::write(out, image),
    })?;
    match existing {
        Existing::Keep => file.put_in_free_place(),
        Existing::ReplaceIf(is_right) => file.replace_if(is_right),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::workers::AbandonSwitch;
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
    fn test_write_file_replaces_only_the_right_file() -> Result<(), Box<dyn Error>> {
        let image = Image::new(1, vec![[0.5; 3]]).ok_or("no image")?;
        for format in FORMATS {
            let folder = TemporaryFolder::new()?;
            let path = folder.path().join("photo");
            let settings = settings(format);
            std::fs::write(&path, "old")?;
            let write = |is_right: bool, workers: &Workers| {
                let is_right = || is_right;
                let existing = Existing::ReplaceIf(&is_right);
                write_file(&path, &image, &settings, existing, workers)
            };
            let result = write(false, &Workers::all());
            assert!(matches!(result, Err(ExportError::Changed)));
            let switch = AbandonSwitch::default();
            switch.abandon();
            let result = write(true, &Workers::all().abandoned_by(&switch));
            assert!(matches!(result, Err(ExportError::Abandoned(_))));
            assert_eq!(std::fs::read(&path)?, b"old");
            write(true, &Workers::all())?;
            let new = folder.path().join("new");
            write_new_file(&new, &image, &settings)?;
            assert!(std::fs::read(&path)? == std::fs::read(&new)?);
            assert_eq!(std::fs::read_dir(folder.path())?.count(), 2);
        }
        Ok(())
    }

    #[test]
    fn test_endings_start_with_the_usual_one() {
        assert_eq!(endings(ExportFormat::Jpeg), ["jpg", "jpeg"]);
        assert_eq!(endings(ExportFormat::Tiff), ["tif", "tiff"]);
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
