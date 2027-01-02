//! The photo as the graphics processor gets it: reduced, in linear sRGB and 16-bit floating-point values.

use editor_core::Abandoned;
use editor_core::image::{Image, LinearSrgb};
use editor_core::preview::QuickImage;
use editor_core::reduce::reduce;
use editor_core::workers::Workers;

/// How many bytes one pixel takes: four values of two bytes.
pub const BYTES_PER_PIXEL: u32 = 8;

/// An image ready to be drawn.
#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    pixels: Vec<[u8; BYTES_PER_PIXEL as usize]>,
}

impl Picture {
    /// This finished image reduced to `size`, its width and height, which must not be larger than the image.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn new(
        image: &Image<LinearSrgb>,
        (width, height): (u32, u32),
        workers: &Workers,
    ) -> Result<Self, Abandoned> {
        let reduced = reduce(image, width as usize, height as usize, workers)?;
        Self::whole(&reduced, workers)
    }

    /// This image at its own size.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn whole(image: &Image<LinearSrgb>, workers: &Workers) -> Result<Self, Abandoned> {
        Self::from_pixels((image.width(), image.height()), image.pixels(), workers)
    }

    /// A quick preview.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn quick(image: &QuickImage, workers: &Workers) -> Result<Self, Abandoned> {
        Self::from_pixels((image.width(), image.height()), image.pixels(), workers)
    }

    fn from_pixels(
        (width, height): (usize, usize),
        colors: &[[f32; 3]],
        workers: &Workers,
    ) -> Result<Self, Abandoned> {
        let mut pixels = vec![[0; BYTES_PER_PIXEL as usize]; colors.len()];
        workers.share_runs(&mut pixels, |first, run| {
            for (pixel, [red, green, blue]) in run.iter_mut().zip(&colors[first..]) {
                // Reducing can take values a little beyond the range of sRGB.
                let halves =
                    [*red, *green, *blue, 1.0].map(|value| half_bits(value.clamp(0.0, 1.0)));
                for (bytes, half) in pixel.as_chunks_mut().0.iter_mut().zip(halves) {
                    *bytes = half.to_ne_bytes();
                }
            }
        })?;
        Ok(Self {
            width: width as u32,
            height: height as u32,
            pixels,
        })
    }

    /// The width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Red, green, blue and an opaque alpha of every pixel, row by row from the top left.
    pub fn bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }
}

/// The 16-bit floating-point value closest to this one from 0 to 1, as its bits. Of two that are equally
/// close, the one whose last bit is 0.
fn half_bits(value: f32) -> u16 {
    /// The smallest value that 16 bits hold with full precision.
    const SMALLEST_NORMAL: f32 = 1.0 / 16_384.0;
    /// The difference between the offsets of the two formats' exponents, in place.
    const EXPONENT_OFFSET: u32 = (127 - 15) << 23;
    if value < SMALLEST_NORMAL {
        // Below it, values are evenly spaced.
        return (value * 16_777_216.0).round_ties_even() as u16;
    }
    let bits = value.to_bits() - EXPONENT_OFFSET;
    let last_kept = (bits >> 13) & 1;
    ((bits + 0xfff + last_kept) >> 13) as u16
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_half_bits_matches_known_values() {
        for (value, bits) in [
            (0.0, 0x0000),
            (2.0_f32.powi(-24), 0x0001),
            (2.0_f32.powi(-14), 0x0400),
            (0.333_333_34, 0x3555),
            (0.5, 0x3800),
            (1.0, 0x3c00),
            // Halfway between two values, where the even one is taken.
            (1.0 - 2.0_f32.powi(-12), 0x3c00),
            (0.5 + 2.0_f32.powi(-12), 0x3800),
            (0.5 + 3.0 * 2.0_f32.powi(-12), 0x3802),
        ] {
            assert_eq!(half_bits(value), bits, "{value}");
        }
    }

    #[test]
    fn test_half_bits_never_falls() {
        let bits: Vec<u16> = (0..=100_000)
            .map(|step| half_bits((step as f32 / 100_000.0).powi(4)))
            .collect();
        assert!(bits.is_sorted());
    }

    #[test]
    fn test_new_limits_values_and_adds_alpha() -> Result<(), Box<dyn Error>> {
        let image = Image::new(1, vec![[-0.5, 0.5, 1.5]]).ok_or("no image")?;
        let picture = Picture::new(&image, (1, 1), &Workers::all())?;
        let expected: Vec<u8> = [0x0000_u16, 0x3800, 0x3c00, 0x3c00]
            .into_iter()
            .flat_map(u16::to_ne_bytes)
            .collect();
        assert_eq!(picture.size(), (1, 1));
        assert_eq!(picture.bytes(), expected);
        Ok(())
    }
}
