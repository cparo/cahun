//! Rendered output, as kept in a baseline.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::export::{ExportFormat, ExportSettings};
use editor_core::image::{EncodedSrgb, Image, Oklab};
use editor_core::workers::Workers;

use crate::error::BaselineError;

/// Linear sRGB to the responses of the eye's three kinds of cone (<https://bottosson.github.io/posts/oklab/>).
/// The comparison has its own 64-bit conversion, so that a change to the editor's cannot change what a
/// difference means.
const SRGB_TO_CONES: [[f64; 3]; 3] = [
    [0.412_221_470_8, 0.536_332_536_3, 0.051_445_994_5],
    [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
    [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
];

/// The cube roots of the cone responses to Oklab.
const CONE_ROOTS_TO_OKLAB: [[f64; 3]; 3] = [
    [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
    [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
    [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
];

/// What the numbers of an output mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Oklab values, as the bits of 32-bit floating-point numbers.
    Oklab,
    /// The 16-bit sRGB values of an exported TIFF file.
    Exported,
}

/// An image that Cahun rendered, with the exact numbers it gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub(crate) kind: Kind,
    pub(crate) width: usize,
    /// Whole rows of pixels, whose numbers `kind` explains.
    pub(crate) pixels: Vec<[u32; 3]>,
}

impl Output {
    /// The output of an edit or of the sensor stage.
    pub fn from_oklab(image: &Image<Oklab>) -> Self {
        let pixels = image.pixels().iter();
        Self {
            kind: Kind::Oklab,
            width: image.width(),
            pixels: pixels.map(|pixel| pixel.map(f32::to_bits)).collect(),
        }
    }

    /// Exports an image as Cahun does, to a TIFF file that is deleted again, and takes the file's values.
    ///
    /// Patent condition (ADR-0103): a compressed image must not be compared with its own source. So no baseline
    /// holds a JPEG file's image, and this one is compared only with what the same steps gave before.
    ///
    /// # Errors
    ///
    /// When the file cannot be written or read.
    pub fn from_export(image: Image<Oklab>) -> Result<Self, BaselineError> {
        let settings = ExportSettings {
            format: ExportFormat::Tiff,
            ..ExportSettings::default()
        };
        let path = temporary_path();
        let written = image_export::write_new_file(&path, &exported(image)?, &settings);
        let bytes = std::fs::read(&path);
        // A file that stays behind in the temporary folder does no harm.
        let _ = std::fs::remove_file(&path);
        written?;
        Self::from_tiff(&bytes?)
    }

    /// The values of a TIFF file that `image_export` wrote.
    pub(crate) fn from_tiff(file: &[u8]) -> Result<Self, BaselineError> {
        read_tiff(file)
    }

    /// The whole image as a screen can show it. Oklab colors outside sRGB lose chroma until they fit, and
    /// lightness above white becomes white, as on export. Values that are not numbers become black.
    pub(crate) fn for_viewing(&self) -> Result<Image<EncodedSrgb>, BaselineError> {
        let pixels = self.pixels.iter();
        let image = match self.kind {
            Kind::Oklab => {
                let pixels = pixels.map(|pixel| {
                    let pixel = pixel.map(f32::from_bits);
                    let is_shown = pixel.iter().all(|number| number.is_finite());
                    if is_shown { pixel } else { [0.0; 3] }
                });
                let image = Image::new(self.width, pixels.collect());
                image.map(exported).transpose()?
            }
            Kind::Exported => {
                let pixels = pixels.map(|pixel| pixel.map(|value| value as f32 / 65_535.0));
                Image::new(self.width, pixels.collect())
            }
        };
        image.ok_or(BaselineError::IncompleteImage)
    }

    /// The number of pixels in a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The pixels in Oklab, row by row from the top left.
    pub fn oklab(&self) -> Vec<[f64; 3]> {
        let convert = |pixel: &[u32; 3]| match self.kind {
            Kind::Oklab => pixel.map(|bits| f64::from(f32::from_bits(bits))),
            Kind::Exported => oklab_from_encoded(pixel.map(|value| f64::from(value) / 65_535.0)),
        };
        self.pixels.iter().map(convert).collect()
    }

    /// Whether the two have the same size and kind.
    pub(crate) fn same_shape(&self, other: &Self) -> bool {
        (self.kind, self.width, self.pixels.len()) == (other.kind, other.width, other.pixels.len())
    }
}

/// The image as Cahun exports it, before its values are rounded.
fn exported(image: Image<Oklab>) -> Result<Image<EncodedSrgb>, BaselineError> {
    let workers = Workers::all();
    Ok(encode_srgb(fit_to_srgb(image, &workers)?, &workers)?)
}

/// A path in the system's temporary folder that nothing else uses.
fn temporary_path() -> PathBuf {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let name = format!("cahun-baseline-{}-{count}.tif", std::process::id());
    std::env::temp_dir().join(name)
}

/// The Oklab color of one sRGB color with its tone encoding, from 0 to 1.
fn oklab_from_encoded(encoded: [f64; 3]) -> [f64; 3] {
    let linear = encoded.map(|value| {
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    let apply = |matrix: [[f64; 3]; 3], [x, y, z]: [f64; 3]| {
        matrix.map(|row| row[0] * x + row[1] * y + row[2] * z)
    };
    apply(
        CONE_ROOTS_TO_OKLAB,
        apply(SRGB_TO_CONES, linear).map(f64::cbrt),
    )
}

/// The values of a TIFF file as `image_export` writes it: uncompressed, with 16 bits for each of three colors.
fn read_tiff(file: &[u8]) -> Result<Output, BaselineError> {
    use BaselineError::ExportedFile;
    let bytes = |at: usize, count: usize| {
        let end = at.checked_add(count);
        let found = end.and_then(|end| file.get(at..end));
        found.ok_or(ExportedFile("it is too short"))
    };
    let little = match bytes(0, 4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return Err(ExportedFile("it is not a TIFF file")),
    };
    let number = |bytes: &[u8]| {
        let add = |sum: u32, byte: &u8| (sum << 8) | u32::from(*byte);
        if little {
            bytes.iter().rev().fold(0, add)
        } else {
            bytes.iter().fold(0, add)
        }
    };
    let read = |at: usize, count: usize| bytes(at, count).map(|bytes| number(bytes) as usize);

    let directory = read(4, 4)?;
    // The numbers of a field, or none if it is missing.
    let field = |wanted: usize| -> Result<Vec<usize>, BaselineError> {
        for entry in 0..read(directory, 2)? {
            let at = directory + 2 + 12 * entry;
            if read(at, 2)? != wanted {
                continue;
            }
            let size = if read(at + 2, 2)? == 3 { 2 } else { 4 };
            let count = read(at + 4, 4)?;
            let fits_inline = count.saturating_mul(size) <= 4;
            let first = if fits_inline {
                at + 8
            } else {
                read(at + 8, 4)?
            };
            return (0..count).map(|i| read(first + i * size, size)).collect();
        }
        Ok(Vec::new())
    };
    if field(258)? != [16, 16, 16] || field(259)? != [1] {
        return Err(ExportedFile("its values are not plain 16-bit ones"));
    }
    let (width, height) = (field(256)?, field(257)?);
    let (&[width], &[height]) = (width.as_slice(), height.as_slice()) else {
        return Err(ExportedFile("its size is missing"));
    };
    let mut pixels = Vec::new();
    for (start, count) in field(273)?.into_iter().zip(field(279)?) {
        let strip = bytes(start, count)?.as_chunks::<6>().0;
        pixels.extend(
            strip
                .iter()
                .map(|pixel| [0, 2, 4].map(|at| number(&pixel[at..at + 2]))),
        );
    }
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(ExportedFile("its size does not suit its values"));
    }
    Ok(Output {
        kind: Kind::Exported,
        width,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_from_export_holds_the_values_of_the_file() -> Result<(), Box<dyn Error>> {
        // White, black, and a color outside sRGB that is fitted into it, in more than one strip.
        let colors = [[1.0, 0.0, 0.0], [0.0; 3], [0.6, 0.4, 0.0]];
        let pixels = (0..300 * 1200).map(|at| colors[at % 3]).collect();
        let output = Output::from_export(Image::new(300, pixels).ok_or("no image")?)?;
        assert_eq!((output.width(), output.pixels.len()), (300, 360_000));
        let found = output.oklab();
        for pixels in found.chunks(3) {
            let &[white, black, color] = pixels else {
                return Err("not whole rows".into());
            };
            for (found, expected) in white.iter().zip(colors[0]) {
                assert!((found - f64::from(expected)).abs() < 1e-4, "{white:?}");
            }
            assert_eq!(black, [0.0; 3]);
            let [lightness, a, b] = color;
            assert!(
                (lightness - 0.6).abs() < 1e-3 && a > 0.15 && a < 0.4,
                "{color:?}"
            );
            assert!(b.abs() < 1e-3, "{color:?}");
        }
        Ok(())
    }

    #[test]
    fn test_for_viewing_fits_oklab_and_keeps_exported_values() -> Result<(), Box<dyn Error>> {
        // Above white, not a number, and far outside sRGB.
        let colors = [[3.0, 0.1, 0.0], [f32::NAN, 0.0, 0.0], [0.6, 0.4, 0.0]];
        let image = Image::new(3, colors.to_vec()).ok_or("no image")?;
        let shown = Output::from_oklab(&image).for_viewing()?;
        let &[white, black, color] = shown.pixels() else {
            return Err("not three pixels".into());
        };
        assert!(white.iter().all(|value| *value > 0.999_999), "{white:?}");
        assert_eq!(black, [0.0; 3]);
        let [lightness, a, b] = oklab_from_encoded(color.map(f64::from));
        assert!((lightness - 0.6).abs() < 1e-3 && a > 0.15 && a < 0.4 && b.abs() < 1e-3);

        let exported = Output {
            kind: Kind::Exported,
            width: 2,
            pixels: vec![[0, 1, 2], [300, 65_534, 65_535]],
        };
        for (shown, stored) in exported
            .for_viewing()?
            .pixels()
            .iter()
            .zip(&exported.pixels)
        {
            assert_eq!(
                &shown.map(|value| (value * 65_535.0).round() as u32),
                stored
            );
        }
        Ok(())
    }

    #[test]
    fn test_read_tiff_rejects_other_files() {
        for bytes in [
            &b""[..],
            b"II*",
            b"PNG.....",
            b"II*\0\xff\xff\xff\xff",
            b"II*\0\x08\0\0\0\0\0",
        ] {
            let result = read_tiff(bytes);
            assert!(matches!(result, Err(BaselineError::ExportedFile(_))));
        }
    }
}
