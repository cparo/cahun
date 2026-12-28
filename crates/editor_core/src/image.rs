//! Color images. Their type states their color space, and whether their values are linear
//! (proportional to light), so that the compiler rejects mixing them.

use std::marker::PhantomData;

/// A color space that an [`RgbImage`] can be in.
pub trait ColorSpace {}

/// The camera's own colors after white balance, linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearCamera;

/// The colors of sRGB (its primaries, with D65 white), linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearSrgb;

/// Standard sRGB, with its tone encoding, so not linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodedSrgb;

impl ColorSpace for LinearCamera {}
impl ColorSpace for LinearSrgb {}
impl ColorSpace for EncodedSrgb {}

/// An image with red, green and blue at every pixel, in the color space `S`.
///
/// Values below 0 and above 1 are allowed. They are colors outside the color space, and highlights
/// brighter than white.
///
/// An image in one color space cannot be used as one in another:
///
/// ```compile_fail,E0308
/// use editor_core::image::{EncodedSrgb, LinearSrgb, RgbImage};
///
/// fn mix(linear: RgbImage<LinearSrgb>) -> RgbImage<EncodedSrgb> {
///     linear
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct RgbImage<S: ColorSpace> {
    width: usize,
    pixels: Vec<[f32; 3]>,
    space: PhantomData<S>,
}

impl<S: ColorSpace> RgbImage<S> {
    /// An image of these pixels, row by row from the top left. `None` unless they fill at least one
    /// row and every row is complete.
    pub fn new(width: usize, pixels: Vec<[f32; 3]>) -> Option<Self> {
        (width > 0 && !pixels.is_empty() && pixels.len().is_multiple_of(width))
            .then(|| Self::from_complete_rows(width, pixels))
    }

    /// Like [`RgbImage::new`], for pixels already known to be whole rows of `width`, not zero.
    pub(crate) fn from_complete_rows(width: usize, pixels: Vec<[f32; 3]>) -> Self {
        Self {
            width,
            pixels,
            space: PhantomData,
        }
    }

    /// The number of pixels in a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The number of rows.
    pub fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    /// The (red, green, blue) pixels, row by row from the top left.
    pub fn pixels(&self) -> &[[f32; 3]] {
        &self.pixels
    }

    /// The image with `change` applied to every pixel, which gives values in the color space `T`.
    pub(crate) fn map<T: ColorSpace>(
        mut self,
        change: impl Fn([f32; 3]) -> [f32; 3],
    ) -> RgbImage<T> {
        for pixel in &mut self.pixels {
            *pixel = change(*pixel);
        }
        RgbImage::from_complete_rows(self.width, self.pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rejects_incomplete_rows() {
        let pixels = |count| vec![[0.0; 3]; count];
        assert!(RgbImage::<LinearSrgb>::new(3, pixels(5)).is_none());
        assert!(RgbImage::<LinearSrgb>::new(3, pixels(0)).is_none());
        assert!(RgbImage::<LinearSrgb>::new(0, pixels(3)).is_none());
        let image = RgbImage::<LinearSrgb>::new(3, pixels(6));
        assert_eq!(image.map(|i| (i.width(), i.height())), Some((3, 2)));
    }
}
