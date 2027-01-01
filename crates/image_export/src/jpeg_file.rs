//! The JPEG format.

use std::io::Write;

use editor_core::export::{ChromaSubsampling, JpegSettings};
use editor_core::image::{EncodedSrgb, Image};
use jpeg_encoder::{
    ChromaSubsamplingMethod, Encoder, EncodingError, ImageBuffer, JpegColorType, SamplingFactor,
};

use crate::color_profile;
use crate::error::ExportError;

/// Writes `image` to `out` as a baseline JPEG file.
pub fn write(
    out: impl Write,
    image: &Image<EncodedSrgb>,
    settings: &JpegSettings,
) -> Result<(), ExportError> {
    let size = |length: usize| u16::try_from(length).map_err(|_| ExportError::TooLarge);
    let rows = Rows {
        width: size(image.width())?,
        height: size(image.height())?,
        image,
    };
    let mut encoder = Encoder::new(out, settings.quality.get());
    // Said outright, since the crate would otherwise choose by the quality.
    encoder.set_sampling_factor(match settings.chroma_subsampling {
        ChromaSubsampling::Ratio444 => SamplingFactor::R_4_4_4,
        ChromaSubsampling::Ratio422 => SamplingFactor::R_4_2_2,
        ChromaSubsampling::Ratio420 => SamplingFactor::R_4_2_0,
        ChromaSubsampling::Ratio411 => SamplingFactor::R_4_1_1,
    });
    encoder.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
    encoder
        .add_icc_profile(&color_profile::srgb())
        .map_err(failed)?;
    encoder.encode_image(rows).map_err(failed)
}

/// The image as the JPEG library asks for it: row by row, in the colors of JPEG files.
struct Rows<'a> {
    width: u16,
    height: u16,
    image: &'a Image<EncodedSrgb>,
}

impl ImageBuffer for Rows<'_> {
    fn get_jpeg_color_type(&self) -> JpegColorType {
        JpegColorType::Ycbcr
    }

    fn width(&self) -> u16 {
        self.width
    }

    fn height(&self) -> u16 {
        self.height
    }

    fn fill_buffers(&self, y: u16, buffers: &mut [Vec<u8>; 4]) {
        let width = usize::from(self.width);
        let start = usize::from(y) * width;
        for pixel in &self.image.pixels()[start..start + width] {
            // The fourth buffer is for files with four colors.
            for (buffer, value) in buffers.iter_mut().zip(to_jpeg_color(*pixel)) {
                buffer.push(value);
            }
        }
    }
}

/// A color as JPEG files hold it (ITU-T T.871): brightness, then how blue and how red it is, where 128 is
/// neutral. Values outside 0 to 1 become the nearest end of it.
///
/// Values are rounded only here, not to 8-bit red, green and blue first.
fn to_jpeg_color(pixel: [f32; 3]) -> [u8; 3] {
    let [red, green, blue] = pixel.map(|value| 255.0 * value.clamp(0.0, 1.0));
    let brightness = 0.299 * red + 0.587 * green + 0.114 * blue;
    let blueness = (blue - brightness) / 1.772 + 128.0;
    let redness = (red - brightness) / 1.402 + 128.0;
    // A cast limits what rounds to 256.
    [brightness, blueness, redness].map(|value| value.round() as u8)
}

/// The JPEG library's error as one of this crate's.
fn failed(error: EncodingError) -> ExportError {
    match error {
        EncodingError::IoError(error) => ExportError::Write(error),
        other => ExportError::Write(std::io::Error::other(other)),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::export::JpegQuality;

    use super::*;

    const CHOICES: [(ChromaSubsampling, [usize; 2]); 4] = [
        (ChromaSubsampling::Ratio444, [1, 1]),
        (ChromaSubsampling::Ratio422, [2, 1]),
        (ChromaSubsampling::Ratio420, [2, 2]),
        (ChromaSubsampling::Ratio411, [4, 1]),
    ];

    /// The file of an image 64 pixels wide and 32 high, with the color that `color` gives each pixel.
    fn file(
        settings: &JpegSettings,
        color: impl Fn(usize, usize) -> [f32; 3],
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let pixels = (0..64 * 32).map(|at| color(at % 64, at / 64)).collect();
        let image = Image::new(64, pixels).ok_or("no image")?;
        let mut file = Vec::new();
        write(&mut file, &image, settings)?;
        Ok(file)
    }

    fn settings(chroma_subsampling: ChromaSubsampling) -> JpegSettings {
        JpegSettings {
            chroma_subsampling,
            ..JpegSettings::default()
        }
    }

    /// The marker and the content of one part of a file.
    type Segment<'f> = (u8, &'f [u8]);

    /// Every segment up to the header of the first scan, after which the pixels start.
    fn segments(file: &[u8]) -> Result<Vec<Segment<'_>>, Box<dyn Error>> {
        let mut rest = file.strip_prefix(b"\xff\xd8").ok_or("not a JPEG file")?;
        let mut found = Vec::new();
        loop {
            let [0xff, marker, high, low, ..] = *rest else {
                return Err("no segment".into());
            };
            let end = 2 + usize::from(u16::from_be_bytes([high, low]));
            found.push((marker, rest.get(4..end).ok_or("cut off")?));
            rest = &rest[end..];
            if marker == 0xda {
                return Ok(found);
            }
        }
    }

    /// The red, green and blue of a JPEG color.
    fn to_rgb([brightness, blueness, redness]: [f32; 3]) -> [f32; 3] {
        let red = brightness + 1.402 * (redness - 128.0);
        let blue = brightness + 1.772 * (blueness - 128.0);
        let green = (brightness - 0.299 * red - 0.114 * blue) / 0.587;
        [red, green, blue].map(|value| value / 255.0)
    }

    #[test]
    fn test_write_gives_a_baseline_file_with_the_chosen_ratio() -> Result<(), Box<dyn Error>> {
        for quality in [1, 95, 100] {
            for (choice, [across, down]) in CHOICES {
                let settings = JpegSettings {
                    quality: JpegQuality::new(quality).ok_or("out of range")?,
                    chroma_subsampling: choice,
                };
                let file = file(&settings, |x, y| [x as f32 / 63.0, y as f32 / 31.0, 0.5])?;
                assert!(file.ends_with(b"\xff\xd9"));
                let segments = segments(&file)?;
                // 0xc0 is baseline. Any other kind of frame has another marker.
                let frame = segments.iter().find(|(marker, _)| *marker == 0xc0);
                let (_, frame) = frame.ok_or("not baseline")?;
                let ratio = (across << 4 | down) as u8;
                // 8 bits, the height, the width, and 3 colors with their number, ratio and table.
                assert_eq!(frame[..6], [8, 0, 32, 0, 64, 3]);
                assert_eq!([frame[7], frame[10], frame[13]], [ratio, 0x11, 0x11]);
            }
        }
        Ok(())
    }

    #[test]
    fn test_write_holds_the_color_profile_and_no_other_metadata() -> Result<(), Box<dyn Error>> {
        let file = file(&JpegSettings::default(), |_, _| [0.5; 3])?;
        let segments = segments(&file)?;
        // Applications' segments, where metadata goes, and comments.
        let metadata: Vec<_> = segments
            .iter()
            .filter(|(marker, _)| (0xe0..=0xef).contains(marker) || *marker == 0xfe)
            .collect();
        let [(0xe0, header), (0xe2, profile)] = metadata[..] else {
            return Err(format!("{metadata:?}").into());
        };
        // The JFIF header, without a resolution or a small picture.
        assert_eq!(&header[..5], b"JFIF\0");
        assert_eq!(header[7..], [0, 0, 1, 0, 1, 0, 0]);
        let profile = profile.strip_prefix(b"ICC_PROFILE\0\x01\x01");
        assert_eq!(profile, Some(color_profile::srgb().as_slice()));
        Ok(())
    }

    #[test]
    fn test_write_averages_the_colors_it_combines() -> Result<(), Box<dyn Error>> {
        // Both colors are equally bright, so that only what is combined differs.
        let (one, other) = ([128.0, 100.0, 180.0], [128.0, 140.0, 100.0]);
        for (choice, [across, down]) in CHOICES {
            let combined = (across * down) as f32;
            // One pixel of each group has the other color.
            let pattern = |x: usize, y: usize| {
                let last = x % across == across - 1 && y % down == down - 1;
                to_rgb(if last { other } else { one })
            };
            let average = to_rgb([0, 1, 2].map(|at| one[at] + (other[at] - one[at]) / combined));
            let chosen = settings(choice);
            let even = file(&chosen, |_, _| average)?;
            assert!(file(&chosen, pattern)? == even, "{choice:?}");
            assert!(file(&chosen, |_, _| to_rgb(one))? != even, "{choice:?}");
            // With every pixel's own color kept, the pattern is still there.
            let full = settings(ChromaSubsampling::Ratio444);
            let is_even = file(&full, pattern)? == file(&full, |_, _| average)?;
            assert_eq!(is_even, combined == 1.0, "{choice:?}");
        }
        Ok(())
    }

    #[test]
    fn test_write_uses_the_quality() -> Result<(), Box<dyn Error>> {
        let size = |quality| -> Result<usize, Box<dyn Error>> {
            let settings = JpegSettings {
                quality: JpegQuality::new(quality).ok_or("out of range")?,
                ..JpegSettings::default()
            };
            Ok(file(&settings, |x, y| [(x * y % 7) as f32 / 6.0; 3])?.len())
        };
        assert!(size(1)? < size(50)? && size(50)? < size(95)? && size(95)? < size(100)?);
        Ok(())
    }

    #[test]
    fn test_write_refuses_an_image_too_large_for_the_format() -> Result<(), Box<dyn Error>> {
        for (width, height) in [(65_536, 1), (1, 65_536)] {
            let image = Image::new(width, vec![[0.5; 3]; width * height]).ok_or("no image")?;
            let result = write(Vec::new(), &image, &JpegSettings::default());
            assert!(matches!(result, Err(ExportError::TooLarge)));
        }
        let image = Image::new(65_535, vec![[0.5; 3]; 65_535]).ok_or("no image")?;
        write(Vec::new(), &image, &JpegSettings::default())?;
        Ok(())
    }

    #[test]
    fn test_to_jpeg_color_gives_the_published_values() {
        for (pixel, expected) in [
            ([0.0, 0.0, 0.0], [0, 128, 128]),
            ([1.0, 1.0, 1.0], [255, 128, 128]),
            ([1.0, 0.0, 0.0], [76, 85, 255]),
            ([0.0, 1.0, 0.0], [150, 44, 21]),
            ([0.0, 0.0, 1.0], [29, 255, 107]),
            // Outside the range.
            ([3.0, -1.0, 0.0], [76, 85, 255]),
        ] {
            assert_eq!(to_jpeg_color(pixel), expected, "{pixel:?}");
        }
    }
}
