//! Color images. Their type states their color space, and whether their values are linear
//! (proportional to light), so that the compiler rejects mixing them.

use std::marker::PhantomData;

use crate::error::Abandoned;
use crate::part::Part;
use crate::sensor::Turn;
use crate::workers::Workers;

/// A color space that an [`Image`] can be in, which says what its three numbers mean.
pub trait ColorSpace: Send + Sync {}

/// The camera's own colors after white balance, linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearCamera;

/// The colors of sRGB (its primaries, with D65 white), linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearSrgb;

/// The colors of Rec. 2020 (its wide primaries, with D65 white), linear. White is (1, 1, 1). Edits that mix light do it in
/// this space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearRec2020;

/// Oklab: lightness, then how green to red and how blue to yellow a color is. Not linear. White is
/// (1, 0, 0). Edits work on images in this space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Oklab;

/// Standard sRGB, with its tone encoding, so not linear. White is (1, 1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodedSrgb;

/// A color space whose values are proportional to light, so that averaging pixels mixes their light.
pub trait Linear: ColorSpace {}

impl Linear for LinearCamera {}
impl Linear for LinearSrgb {}
impl Linear for LinearRec2020 {}

impl ColorSpace for LinearCamera {}
impl ColorSpace for LinearSrgb {}
impl ColorSpace for LinearRec2020 {}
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

    /// How much memory the pixels take, in bytes.
    pub fn bytes(&self) -> usize {
        size_of_val(self.pixels.as_slice())
    }

    /// A copy of the image, made on several cores.
    pub(crate) fn copied(&self, workers: &Workers) -> Result<Self, Abandoned> {
        let mut pixels = vec![[0.0; 3]; self.pixels.len()];
        workers.share_runs(&mut pixels, |first, run| {
            run.copy_from_slice(&self.pixels[first..][..run.len()]);
        })?;
        Ok(Self::from_complete_rows(self.width, pixels))
    }

    /// A copy of this part of the image, which must lie in it.
    pub(crate) fn part(&self, part: &Part, workers: &Workers) -> Result<Self, Abandoned> {
        let mut pixels = vec![[0.0; 3]; part.width * part.height];
        workers.share_rows(&mut pixels, part.width, |first, rows| {
            for (row, pixels) in (part.top + first..).zip(rows.chunks_exact_mut(part.width)) {
                pixels.copy_from_slice(&self.pixels[row * self.width + part.left..][..part.width]);
            }
        })?;
        Ok(Self::from_complete_rows(part.width, pixels))
    }

    /// The image with `change` applied to every pixel, which gives values in the color space `T`.
    pub(crate) fn map<T: ColorSpace>(
        mut self,
        workers: &Workers,
        change: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    ) -> Result<Image<T>, Abandoned> {
        workers.share_runs(&mut self.pixels, |_, pixels| {
            for pixel in pixels {
                *pixel = change(*pixel);
            }
        })?;
        Ok(Image::from_complete_rows(self.width, self.pixels))
    }

    /// The image with `change` applied to every pixel and the number for it in `numbers`, which has one for
    /// each pixel in the same order.
    pub(crate) fn map_with(
        mut self,
        numbers: &[f32],
        workers: &Workers,
        change: impl Fn([f32; 3], f32) -> [f32; 3] + Sync,
    ) -> Result<Self, Abandoned> {
        workers.share_runs(&mut self.pixels, |first, pixels| {
            for (pixel, number) in pixels.iter_mut().zip(&numbers[first..]) {
                *pixel = change(*pixel, *number);
            }
        })?;
        Ok(self)
    }

    /// The image turned by this much. Pixels move without changing.
    pub(crate) fn turned(self, turn: Turn, workers: &Workers) -> Result<Self, Abandoned> {
        let (width, height) = (self.width, self.height());
        let new_width = match turn {
            Turn::None => return Ok(self),
            Turn::Half => width,
            Turn::Clockwise | Turn::Counterclockwise => height,
        };
        let mut pixels = vec![[0.0; 3]; self.pixels.len()];
        workers.share_rows(&mut pixels, new_width, |first, rows| {
            for (row, pixels) in (first..).zip(rows.chunks_exact_mut(new_width)) {
                for (column, pixel) in pixels.iter_mut().enumerate() {
                    let (old_row, old_column) = match turn {
                        Turn::None => (row, column),
                        Turn::Clockwise => (height - 1 - column, row),
                        Turn::Half => (height - 1 - row, width - 1 - column),
                        Turn::Counterclockwise => (column, width - 1 - row),
                    };
                    *pixel = self.pixels[old_row * width + old_column];
                }
            }
        })?;
        Ok(Self::from_complete_rows(new_width, pixels))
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
    fn test_turned_moves_every_pixel_to_its_place() -> Result<(), Abandoned> {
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
            let turned = image.clone().turned(turn, &Workers::all())?;
            assert_eq!(turned.width(), width, "{turn:?}");
            assert_eq!(turned.height(), 6 / width, "{turn:?}");
            let expected = expected.map(|value| [value as f32; 3]);
            assert_eq!(turned.pixels(), expected, "{turn:?}");
        }
        Ok(())
    }
}
