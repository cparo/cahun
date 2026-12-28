//! The TIFF format.

use std::io::{Seek, Write};

use editor_core::image::{EncodedSrgb, RgbImage};
use tiff::TiffError;
use tiff::encoder::{TiffEncoder, colortype::RGB16};

use crate::error::ExportError;

/// Writes `image` to `out` as a TIFF file with 16 bits for each color.
pub fn write(out: impl Write + Seek, image: &RgbImage<EncodedSrgb>) -> Result<(), ExportError> {
    let size = |length: usize| u32::try_from(length).map_err(|_| ExportError::TooLarge);
    let (width, height) = (size(image.width())?, size(image.height())?);
    let mut encoder = TiffEncoder::new(out).map_err(failed)?;
    let mut file = encoder.new_image::<RGB16>(width, height).map_err(failed)?;
    // One strip at a time, so that the rounded copy of the image stays small.
    let mut values = image.pixels().iter().flatten().map(|value| round(*value));
    let mut strip: Vec<u16> = Vec::new();
    loop {
        let count =
            usize::try_from(file.next_strip_sample_count()).map_err(|_| ExportError::TooLarge)?;
        if count == 0 {
            break;
        }
        strip.clear();
        strip.extend(values.by_ref().take(count));
        file.write_strip(&strip).map_err(failed)?;
    }
    file.finish().map_err(failed)
}

/// A value from 0 to 1 as a 16-bit number. Values outside that range become the nearest end of it.
fn round(value: f32) -> u16 {
    (value.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16
}

/// The TIFF library's error as one of this crate's.
fn failed(error: TiffError) -> ExportError {
    match error {
        TiffError::IoError(error) => ExportError::Write(error),
        TiffError::IntSizeError | TiffError::LimitsExceeded => ExportError::TooLarge,
        other => ExportError::Write(std::io::Error::other(other)),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::io::Cursor;

    use tiff::ColorType;
    use tiff::decoder::{Decoder, DecodingResult};

    use super::*;

    #[test]
    fn test_write_keeps_every_pixel() -> Result<(), Box<dyn Error>> {
        // Large enough for more than one strip.
        let (width, height) = (700, 500);
        let pixels: Vec<[f32; 3]> = (0..width * height)
            .map(|at| [0, 1, 2].map(|color| ((3 * at + color) % 65536) as f32 / 65535.0))
            .collect();
        let image = RgbImage::new(width, pixels).ok_or("no image")?;
        let mut file = Cursor::new(Vec::new());
        write(&mut file, &image)?;
        file.set_position(0);
        let mut decoder = Decoder::new(file)?;
        assert_eq!(decoder.dimensions()?, (width as u32, height as u32));
        assert_eq!(decoder.colortype()?, ColorType::RGB(16));
        assert!(decoder.strip_count()? > 1);
        let DecodingResult::U16(values) = decoder.read_image()? else {
            return Err("not 16-bit".into());
        };
        let expected: Vec<u16> = (0..3 * width * height)
            .map(|at| (at % 65536) as u16)
            .collect();
        assert!(values == expected);
        Ok(())
    }

    #[test]
    fn test_round_limits_values_outside_the_range() {
        let rounded = [-0.5, 0.0, 0.5, 1.0, 3.0].map(round);
        assert_eq!(rounded, [0, 0, 32768, 65535, 65535]);
    }
}
