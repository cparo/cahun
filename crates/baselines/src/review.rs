//! Shows a person each flagged change: the old and the new image side by side, with their numbers.
//!
//! Patent conditions (ADR-0103): the two whole images and the numbers for them are all that may be shown. There
//! must be no difference image, no highlight or mask, no part chosen or enlarged by where the two differ, and no
//! switching between them in one place. So both are in one file, at the same size, and nothing here looks at
//! where they differ.

use std::path::{Path, PathBuf};

use editor_core::export::{ExportFormat, ExportSettings};
use editor_core::image::{EncodedSrgb, Image};

use crate::case::{Case, compare_all};
use crate::error::BaselineError;
use crate::output::Output;
use crate::store;

/// The width of the gray strip between the two images, in pixels.
const GAP: usize = 16;

/// The strip's color, and that of the space below the shorter of two images.
const GRAY: [f32; 3] = [0.5; 3];

/// What a person needs to know and decide, after the list of flagged changes.
const WHAT_NOW: &str = "\
Each image file shows the whole old image on the left and the whole new one on the right, pixel for pixel.
The files are 16-bit sRGB. Colors outside sRGB are shown with less chroma, at the same hue and lightness,
until they fit. Lightness above white is shown as white, and values that are not numbers as black. So a
change out there can be invisible here, but it does count in the numbers, which come from the full values.

STOP: a person must decide on each flagged change.
An agent must not choose, and must not settle any of them by itself. Show the person the images and numbers
above, and ask for one outcome for each baseline:

  Outcome        Baseline  Threshold
  reject         stays     stays                              (undo the change to the code)
  new-threshold  stays     raised to the accepted difference
  new-baseline   new       carried over
  new-both       new       raised to the accepted difference

Then, for each baseline by name: cargo xtask settle-baseline <name> <outcome>

Once Cahun is released, a new baseline also needs a new version of the edit, and the old version keeps its code,
baselines and thresholds. Until then the version stays.
";

/// What the comparison of every baseline found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// How many changes are flagged.
    pub flagged: usize,
    /// What to tell the person. It is in the folder with the images too.
    pub text: String,
}

/// Where the images and numbers go. Git ignores it.
pub(crate) fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/flagged-changes")
}

/// Compares every baseline, and writes the old and new image of each flagged one into a folder, in place of what
/// the last review left there.
///
/// # Errors
///
/// When a file cannot be written or deleted.
pub fn review() -> Result<Review, BaselineError> {
    let folder = folder();
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    let (mut flagged, mut text) = (0, String::new());
    for (name, result) in compare_all() {
        let line = match result {
            Ok(comparison) if !comparison.is_flagged() => continue,
            Ok(comparison) => comparison.to_string(),
            Err(error) => format!("{name:<32} FLAGGED: {error}"),
        };
        flagged += 1;
        text += &format!("{line}\n");
        std::fs::create_dir_all(&folder)?;
        let case = Case::named(name)?;
        text += &match case.render() {
            // A damaged baseline cannot be shown. The line above says that it is damaged.
            Ok(new) => {
                let old = store::read_if_any(&case.path()).unwrap_or(None);
                let path = show(&folder, name, old.as_ref(), &new)?;
                format!("  {}\n\n", path.canonicalize()?.display())
            }
            Err(_) => "  There is no new image to show.\n\n".to_owned(),
        };
    }
    if flagged == 0 {
        text = "Nothing is flagged, so there is nothing to settle.\n".to_owned();
    } else {
        text = format!("{flagged} flagged:\n\n{text}{WHAT_NOW}");
        std::fs::write(folder.join("numbers.txt"), &text)?;
    }
    Ok(Review { flagged, text })
}

/// Writes the images of one baseline for viewing, and a record of them for [`settle`](crate::settle::settle).
/// Gives the path of the image file.
pub(crate) fn show(
    folder: &Path,
    name: &str,
    old: Option<&Output>,
    new: &Output,
) -> Result<PathBuf, BaselineError> {
    let sides = match old {
        Some(_) => "old-left-new-right",
        None => "new-only",
    };
    let path = folder.join(format!("{name}.{sides}.tif"));
    let settings = ExportSettings {
        format: ExportFormat::Tiff,
        ..ExportSettings::default()
    };
    image_export::write_new_file(&path, &side_by_side(old, new)?, &settings)?;
    std::fs::write(record_path(folder, name), record(old, new))?;
    Ok(path)
}

/// Where the record of what was shown for a baseline is.
pub(crate) fn record_path(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{name}.shown"))
}

/// The exact numbers of the images that were shown, so that nothing else can be accepted in their place.
pub(crate) fn record(old: Option<&Output>, new: &Output) -> Vec<u8> {
    let mut record = old.map(store::write).unwrap_or_default();
    record.extend(store::write(new));
    record
}

/// Both whole images in one, the old one on the left.
fn side_by_side(old: Option<&Output>, new: &Output) -> Result<Image<EncodedSrgb>, BaselineError> {
    let images = [old, Some(new)].into_iter().flatten();
    let images: Vec<Image<EncodedSrgb>> = images
        .map(Output::for_viewing)
        .collect::<Result<_, BaselineError>>()?;
    let height = images.iter().map(Image::height).max().unwrap_or(0);
    let mut pixels = Vec::new();
    for row in 0..height {
        for (at, image) in images.iter().enumerate() {
            if at > 0 {
                pixels.extend([GRAY; GAP]);
            }
            match image.pixels().chunks(image.width()).nth(row) {
                Some(row) => pixels.extend(row),
                None => pixels.extend(vec![GRAY; image.width()]),
            }
        }
    }
    let width = pixels.len() / height.max(1);
    Image::new(width, pixels).ok_or(BaselineError::IncompleteImage)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::image::Oklab;
    use test_files::folder::TemporaryFolder;

    use super::*;

    /// An image of this size in one color, except for its first pixel.
    fn output(width: usize, height: usize, color: [f32; 3]) -> Result<Output, Box<dyn Error>> {
        let mut pixels = vec![color; width * height];
        pixels[0] = [0.0; 3];
        let image: Image<Oklab> = Image::new(width, pixels).ok_or("no image")?;
        Ok(Output::from_oklab(&image))
    }

    #[test]
    fn test_show_writes_both_whole_images_and_nothing_else() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let (old, new) = (
            output(5, 3, [1.0, 0.0, 0.0])?,
            output(5, 3, [0.6, 0.0, 0.0])?,
        );
        let path = show(folder.path(), "name", Some(&old), &new)?;
        let mut files = Vec::new();
        for file in std::fs::read_dir(folder.path())? {
            files.push(file?.path());
        }
        files.sort();
        assert_eq!(files, [path.clone(), record_path(folder.path(), "name")]);

        let shown = Output::from_tiff(&std::fs::read(path)?)?;
        assert_eq!(shown.width(), 5 + GAP + 5);
        let pixels = shown.oklab();
        assert_eq!(pixels.len(), 3 * shown.width());
        for (at, pixel) in pixels.iter().enumerate() {
            let (row, column) = (at / shown.width(), at % shown.width());
            let expected = match column {
                0 | 21 if row == 0 => 0.0,
                0..5 => 1.0,
                5..21 => continue,
                _ => 0.6,
            };
            assert!((pixel[0] - expected).abs() < 1e-3, "{row} {column}");
        }
        Ok(())
    }

    #[test]
    fn test_side_by_side_takes_other_sizes_and_a_missing_baseline() -> Result<(), Box<dyn Error>> {
        let (small, large) = (output(2, 2, [0.5; 3])?, output(3, 4, [0.5; 3])?);
        for (old, new) in [(&small, &large), (&large, &small)] {
            let image = side_by_side(Some(old), new)?;
            assert_eq!((image.width(), image.height()), (2 + GAP + 3, 4));
        }
        let image = side_by_side(None, &small)?;
        assert_eq!((image.width(), image.height()), (2, 2));
        Ok(())
    }

    #[test]
    fn test_record_changes_with_either_image() -> Result<(), Box<dyn Error>> {
        let (one, other) = (
            output(2, 2, [0.5; 3])?,
            output(2, 2, [0.5, 0.5, 0.500_001])?,
        );
        let shown = record(Some(&one), &other);
        assert_ne!(shown, record(Some(&one), &one));
        assert_ne!(shown, record(Some(&other), &other));
        assert_ne!(shown, record(None, &other));
        Ok(())
    }

    #[test]
    fn test_folder_is_ignored_by_git() {
        let folder = folder();
        assert!(folder.ends_with("target/flagged-changes"), "{folder:?}");
    }
}
