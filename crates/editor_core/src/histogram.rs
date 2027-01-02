//! How much of an image has each lightness, for the user to look at behind a tone curve.
//!
//! Patent condition (ADR-0092, which ADR-0142 extends to histograms): a tone curve must never be derived from this.
//! Nothing in this crate may use it to calculate, suggest or adjust a curve. It only counts.

use crate::error::Abandoned;
use crate::frame::Framed;
use crate::image::{Image, Oklab};
use crate::tone_curve::{ToneCurve, stops};
use crate::workers::Workers;

/// How many pixels a thread counts at a time.
const PIECE: usize = 1 << 17;

/// How many pixels of an image have a lightness in each part of the tone curve's grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Histogram {
    bins: [u32; Self::BINS],
    below: u32,
    above: u32,
}

impl Histogram {
    /// How many equal parts the grid's 16 stops are divided in.
    pub const BINS: usize = 256;

    const EMPTY: Self = Self {
        bins: [0; Self::BINS],
        below: 0,
        above: 0,
    };

    /// Counts the pixels of this image that show the photo, but not those beside a photo that was turned in it. It must have
    /// every pixel that does.
    pub(crate) fn of_photo(framed: &Framed, workers: &Workers) -> Result<Self, Abandoned> {
        let (pose, has) = (framed.frame.pose(), framed.has);
        if pose.is_filled() {
            return Self::of(&framed.image, workers);
        }
        Self::where_shown(&framed.image, workers, |at| {
            pose.shows_photo(has.left + at % has.width, has.top + at / has.width)
        })
    }

    /// Counts the pixels of this image.
    pub(crate) fn of(image: &Image<Oklab>, workers: &Workers) -> Result<Self, Abandoned> {
        Self::where_shown(image, workers, |_| true)
    }

    /// Counts the pixels at the places for which `is_shown` says so, counted row by row.
    fn where_shown(
        image: &Image<Oklab>,
        workers: &Workers,
        is_shown: impl Fn(usize) -> bool + Sync,
    ) -> Result<Self, Abandoned> {
        let pieces = image.pixels().chunks(PIECE);
        let mut counted = vec![Self::EMPTY; pieces.len()];
        workers.share(
            pieces.zip(&mut counted).enumerate(),
            || (),
            |(), (piece, (pixels, counts))| {
                for (at, [lightness, ..]) in (piece * PIECE..).zip(pixels) {
                    if is_shown(at) {
                        counts.count(*lightness);
                    }
                }
            },
        )?;
        let mut all = Self::EMPTY;
        for counts in &counted {
            all.below += counts.below;
            all.above += counts.above;
            for (sum, count) in all.bins.iter_mut().zip(counts.bins) {
                *sum += count;
            }
        }
        Ok(all)
    }

    fn count(&mut self, lightness: f32) {
        let (min, max) = (ToneCurve::GRID.min, ToneCurve::GRID.max);
        // Zero gives negative infinity, and anything below it no number at all.
        let stops = stops(lightness);
        if stops > max {
            self.above += 1;
        } else if stops >= min {
            let bin = (stops - min) / (max - min) * Self::BINS as f32;
            self.bins[(bin as usize).min(Self::BINS - 1)] += 1;
        } else {
            self.below += 1;
        }
    }

    /// The number of pixels in each part of the grid, from -12 to +4 stops. A pixel between two parts counts for the
    /// brighter one.
    pub fn bins(&self) -> &[u32; Self::BINS] {
        &self.bins
    }

    /// The number of pixels darker than the grid, with those whose lightness is zero or negative.
    pub fn below(&self) -> u32 {
        self.below
    }

    /// The number of pixels brighter than the grid.
    pub fn above(&self) -> u32 {
        self.above
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::num::NonZeroUsize;

    use super::*;

    fn histogram(lightness: &[f32], workers: &Workers) -> Result<Histogram, Box<dyn Error>> {
        let pixels = lightness.iter().map(|value| [*value, 0.3, -0.2]).collect();
        let image = Image::new(1, pixels).ok_or("no image")?;
        Ok(Histogram::of(&image, workers)?)
    }

    /// The bins that are not empty.
    fn filled(histogram: &Histogram) -> Vec<(usize, u32)> {
        let bins = histogram.bins().iter().copied().enumerate();
        bins.filter(|(_, count)| *count > 0).collect()
    }

    #[test]
    fn test_histogram_counts_each_lightness_in_its_place() -> Result<(), Box<dyn Error>> {
        // In stops: -12, -9, -6, 0 (twice) and 3, all exact in binary.
        let found = histogram(
            &[0.0625, 0.125, 0.25, 1.0, 1.0, 2.0],
            &Workers::limited_to(NonZeroUsize::MIN),
        )?;
        assert_eq!(
            filled(&found),
            [(0, 1), (48, 1), (96, 1), (192, 2), (240, 1)]
        );
        assert_eq!((found.below(), found.above()), (0, 0));
        Ok(())
    }

    #[test]
    fn test_histogram_counts_what_is_beyond_the_grid_apart() -> Result<(), Box<dyn Error>> {
        let end = (4.0_f32 / 3.0).exp2();
        let found = histogram(
            &[0.0624, 1e-30, 0.0, -0.0, -1e-9, -2.0, end - 1e-5, 2.53, 1e9],
            &Workers::all(),
        )?;
        assert_eq!(filled(&found), [(255, 1)]);
        assert_eq!((found.below(), found.above()), (6, 2));
        Ok(())
    }

    #[test]
    fn test_histogram_counts_every_pixel_once_with_any_number_of_threads()
    -> Result<(), Box<dyn Error>> {
        let values = (0..3 * PIECE + 77).map(|at| (at * 7919 % 10_007) as f32 * 3e-4 - 0.1);
        let values: Vec<f32> = values.collect();
        let one = histogram(&values, &Workers::limited_to(NonZeroUsize::MIN))?;
        assert_eq!(one, histogram(&values, &Workers::all())?);
        let counted = one.bins().iter().sum::<u32>() + one.below() + one.above();
        assert_eq!(counted as usize, values.len());
        Ok(())
    }
}
