//! Color images. Their type states their color space, and whether their values are linear
//! (proportional to light), so that the compiler rejects mixing them.

use std::marker::PhantomData;

use crate::sensor::Turn;

/// A color space that an [`Image`] can be in, which says what its three numbers mean.
pub trait ColorSpace {}

/// The camera's own colors after white balance, linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearCamera;

/// The colors of sRGB (its primaries, with D65 white), linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearSrgb;

/// Oklab: lightness, then how green to red and how blue to yellow a color is. Not linear. White is
/// (1, 0, 0). Edits work on images in this space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Oklab;

/// Standard sRGB, with its tone encoding, so not linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodedSrgb;

impl ColorSpace for LinearCamera {}
impl ColorSpace for LinearSrgb {}
impl ColorSpace for Oklab {}
impl ColorSpace for EncodedSrgb {}

/// An image with three numbers at every pixel, whose meaning the color space `S` gives: red, green and
/// blue, unless it says otherwise.
///
/// Values below 0 and above 1 are allowed. They are colors outside the color space, and highlights
/// brighter than white.
///
/// An image in one color space cannot be used as one in another:
///
/// ```compile_fail,E0308
/// use editor_core::image::{EncodedSrgb, Image, LinearSrgb};
///
/// fn mix(linear: Image<LinearSrgb>) -> Image<EncodedSrgb> {
///     linear
/// }
/// ```
///
/// ```compile_fail,E0308
/// use editor_core::image::{Image, LinearSrgb, Oklab};
///
/// fn mix(working: Image<Oklab>) -> Image<LinearSrgb> {
///     working
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Image<S: ColorSpace> {
    width: usize,
    pixels: Vec<[f32; 3]>,
    space: PhantomData<S>,
}

impl<S: ColorSpace> Image<S> {
    /// An image of these pixels, row by row from the top left. `None` unless they fill at least one
    /// row and every row is complete.
    pub fn new(width: usize, pixels: Vec<[f32; 3]>) -> Option<Self> {
        (width > 0 && !pixels.is_empty() && pixels.len().is_multiple_of(width))
            .then(|| Self::from_complete_rows(width, pixels))
    }

    /// Like [`Image::new`], for pixels already known to be whole rows of `width`, not zero.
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

    /// The pixels, row by row from the top left.
    pub fn pixels(&self) -> &[[f32; 3]] {
        &self.pixels
    }

    /// The image with `change` applied to every pixel, which gives values in the color space `T`.
    pub(crate) fn map<T: ColorSpace>(mut self, change: impl Fn([f32; 3]) -> [f32; 3]) -> Image<T> {
        for pixel in &mut self.pixels {
            *pixel = change(*pixel);
        }
        Image::from_complete_rows(self.width, self.pixels)
    }

    /// The image with `change` applied to every pixel and the number for it in `numbers`, which has one for
    /// each pixel in the same order.
    pub(crate) fn map_with(
        mut self,
        numbers: &[f32],
        change: impl Fn([f32; 3], f32) -> [f32; 3],
    ) -> Self {
        for (pixel, number) in self.pixels.iter_mut().zip(numbers) {
            *pixel = change(*pixel, *number);
        }
        self
    }

    /// The image turned by this much. Pixels move without changing.
    pub(crate) fn turned(mut self, turn: Turn) -> Self {
        let (width, height) = (self.width, self.height());
        // Goes through the new image row by row, taking each pixel from its old row and column.
        let quarter = |from: &dyn Fn(usize, usize) -> (usize, usize)| {
            let mut pixels = Vec::with_capacity(self.pixels.len());
            for row in 0..width {
                pixels.extend((0..height).map(|column| {
                    let (old_row, old_column) = from(row, column);
                    self.pixels[old_row * width + old_column]
                }));
            }
            Self::from_complete_rows(height, pixels)
        };
        match turn {
            Turn::None => self,
            Turn::Clockwise => quarter(&|row, column| (height - 1 - column, row)),
            Turn::Half => {
                self.pixels.reverse();
                self
            }
            Turn::Counterclockwise => quarter(&|row, column| (column, width - 1 - row)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rejects_incomplete_rows() {
        let pixels = |count| vec![[0.0; 3]; count];
        assert!(Image::<LinearSrgb>::new(3, pixels(5)).is_none());
        assert!(Image::<LinearSrgb>::new(3, pixels(0)).is_none());
        assert!(Image::<LinearSrgb>::new(0, pixels(3)).is_none());
        let image = Image::<LinearSrgb>::new(3, pixels(6));
        assert_eq!(image.map(|i| (i.width(), i.height())), Some((3, 2)));
    }

    #[test]
    fn test_turned_moves_every_pixel_to_its_place() {
        // 0 1 2
        // 3 4 5
        let pixels = (0..6).map(|at| [at as f32; 3]).collect();
        let image = Image::<Oklab>::from_complete_rows(3, pixels);
        for (turn, width, expected) in [
            (Turn::None, 3, [0, 1, 2, 3, 4, 5]),
            (Turn::Clockwise, 2, [3, 0, 4, 1, 5, 2]),
            (Turn::Half, 3, [5, 4, 3, 2, 1, 0]),
            (Turn::Counterclockwise, 2, [2, 5, 1, 4, 0, 3]),
        ] {
            let turned = image.clone().turned(turn);
            assert_eq!(turned.width(), width, "{turn:?}");
            assert_eq!(turned.height(), 6 / width, "{turn:?}");
            let expected = expected.map(|value| [value as f32; 3]);
            assert_eq!(turned.pixels(), expected, "{turn:?}");
        }
    }
}
