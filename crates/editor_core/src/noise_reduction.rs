//! Noise reduction: each sensor value becomes a weighted average of the values of its own color around it.

use std::ops::Range;

use crate::demosaic::Mosaic;
use crate::error::{Abandoned, EditError};
use crate::noise::Noise;
use crate::sensor::TILE;
use crate::setting::NumberSetting;
use crate::workers::{ROWS, Workers};

/// How far from a pixel the average reaches, in pixels.
const RADIUS: isize = 5;

/// The standard deviation of the normal distribution by which weights fall with distance, in pixels.
const DISTANCE_SIGMA: f32 = 2.5;

/// How many times the noise differences are compared with, at an amount of 1.
const STRENGTH: f32 = 2.5;

/// The lowest weight, before distance counts. It is far too small to change a result.
const LOWEST_WEIGHT: f32 = 1e-30;

/// How often [`fade`] squares a number.
const SQUARINGS: i32 = 6;

/// The noise reduction step of the sensor stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseReduction {
    version: u32,
    amount: f32,
}

impl NoiseReduction {
    /// The versions of this step, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// How much of the noise to remove.
    pub const AMOUNT: NumberSetting = NumberSetting {
        min: 0.0,
        max: 1.0,
        default: 0.0,
    };

    /// Noise reduction of this version, with this amount.
    ///
    /// # Errors
    ///
    /// When there is no such version, or the amount is out of range.
    pub fn new(version: u32, amount: f32) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        Ok(Self {
            version,
            amount: Self::AMOUNT.check(amount)?,
        })
    }

    /// Which version of the step this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// How much of the noise to remove. At 0 the step changes nothing.
    pub fn amount(&self) -> f32 {
        self.amount
    }

    /// The values with their noise reduced, in the same order. They must have the black level subtracted, and be
    /// in the units that `noise` was measured in. The amount must be above 0. No value is limited.
    pub(crate) fn apply(
        &self,
        mosaic: &Mosaic<'_>,
        noise: &Noise,
        workers: &Workers,
    ) -> Result<Vec<f32>, Abandoned> {
        let width = mosaic.crop.width;
        // Patent condition (ADR-0042, ADR-0101): every average reads only these values, from before the step.
        // Results go elsewhere.
        let before = Phases::new(mosaic.values, width, workers)?;
        let neighbors = neighbors(mosaic);
        let averager = || Averager {
            before: &before,
            noise,
            strength: STRENGTH * self.amount,
            totals: vec![Total::default(); width.div_ceil(TILE)],
        };
        let mut reduced = vec![0.0; mosaic.values.len()];
        let pieces = reduced.chunks_mut(ROWS * width).enumerate();
        workers.share(pieces, averager, |averager, (piece, rows)| {
            for (row, to) in (piece * ROWS..).zip(rows.chunks_exact_mut(width)) {
                for phase in 0..TILE.min(width) {
                    averager.average(row, phase, &neighbors[row % TILE * TILE + phase], to);
                }
            }
        })?;
        Ok(reduced)
    }
}

/// The newest version, with an amount of 0.
impl Default for NoiseReduction {
    fn default() -> Self {
        Self {
            version: 1,
            amount: Self::AMOUNT.default,
        }
    }
}

/// A pixel of the same color near the one being worked on.
struct Neighbor {
    down: isize,
    right: isize,
    /// Its weight if it has the same value.
    weight: f32,
}

/// For each place in a tile of the image, the other pixels of its color within reach.
fn neighbors(mosaic: &Mosaic<'_>) -> Vec<Vec<Neighbor>> {
    let places = (0..TILE * TILE).map(|at| {
        // One tile further on, so that no position is below zero.
        let (row, column) = (at / TILE + TILE, at % TILE + TILE);
        let steps = (-RADIUS..=RADIUS)
            .flat_map(|down| (-RADIUS..=RADIUS).map(move |right| (down, right)))
            .filter(|(down, right)| (1..=RADIUS * RADIUS).contains(&(down * down + right * right)));
        steps
            .filter(|(down, right)| {
                let near_row = row.wrapping_add_signed(*down);
                let near_column = column.wrapping_add_signed(*right);
                mosaic.color(near_row, near_column) == mosaic.color(row, column)
            })
            .map(|(down, right)| Neighbor {
                down,
                right,
                weight: distance_weight(down * down + right * right),
            })
            .collect()
    });
    places.collect()
}

/// How much a pixel counts at the square of this distance.
fn distance_weight(squared: isize) -> f32 {
    (-(squared as f32) / (2.0 * DISTANCE_SIGMA * DISTANCE_SIGMA)).exp()
}

/// Close to `exp(-x)`, for `x` from 0 up. The processor can do plain arithmetic for several pixels at once.
fn fade(x: f32) -> f32 {
    let mut weight = 1.0 / (1.0 + x / 2.0_f32.powi(SQUARINGS));
    for _ in 0..SQUARINGS {
        weight *= weight;
    }
    // Patent condition (ADR-0101): weights fade smoothly, and no difference cuts one to 0. Without this,
    // rounding would.
    weight.max(LOWEST_WEIGHT)
}

/// Sensor values with every sixth one of a row side by side, as those have the same color and the same
/// neighbors. This lets the processor work on several at once.
struct Phases {
    /// Each row's pixels at 0, 6, 12 and so on, then those at 1, 7, 13 and so on, up to 5.
    values: Vec<f32>,
    /// The number of pixels in a row of the image.
    width: usize,
    /// The room for each sixth of a row.
    room: usize,
}

impl Phases {
    fn new(values: &[f32], width: usize, workers: &Workers) -> Result<Self, Abandoned> {
        let room = width.div_ceil(TILE);
        let mut sorted = vec![0.0; values.len() / width * room * TILE];
        workers.share_rows(&mut sorted, room * TILE, |first, rows| {
            let from = values[first * width..].chunks_exact(width);
            for (from, to) in from.zip(rows.chunks_exact_mut(room * TILE)) {
                for (phase, to) in to.chunks_exact_mut(room).enumerate() {
                    let from = from.iter().skip(phase).step_by(TILE);
                    for (from, to) in from.zip(to) {
                        *to = *from;
                    }
                }
            }
        })?;
        Ok(Self {
            values: sorted,
            width,
            room,
        })
    }

    fn height(&self) -> usize {
        self.values.len() / (self.room * TILE)
    }

    /// The values of a row that are this far into their group of six.
    fn get(&self, row: usize, phase: usize) -> &[f32] {
        let start = (row * TILE + phase) * self.room;
        &self.values[start..start + (self.width - phase).div_ceil(TILE)]
    }
}

/// An average being added up.
#[derive(Clone, Copy, Default)]
struct Total {
    /// What the square of a difference is multiplied by to compare it with the noise.
    compare: f32,
    values: f32,
    weights: f32,
}

/// Averages one sixth of a row after another.
struct Averager<'a> {
    before: &'a Phases,
    noise: &'a Noise,
    /// How many times the noise differences are compared with.
    strength: f32,
    /// Room for the averages.
    totals: Vec<Total>,
}

impl Averager<'_> {
    /// Averages the pixels of a row that are `phase` into their group of six, and puts the results in their
    /// places in the row `to`.
    fn average(&mut self, row: usize, phase: usize, neighbors: &[Neighbor], to: &mut [f32]) {
        let centers = self.before.get(row, phase);
        for (total, center) in self.totals.iter_mut().zip(centers) {
            // Patent condition (ADR-0042, ADR-0101): the noise level comes from the center pixel's own value,
            // never from an average around it.
            let variance = self.noise.variance(*center);
            *total = Total {
                // Limited, as a tiny amount would give infinity, and that times 0 is not a number.
                compare: (1.0 / (self.strength * self.strength * variance)).min(f32::MAX),
                values: *center,
                weights: 1.0,
            };
        }
        for neighbor in neighbors {
            let Some(near_row) = row.checked_add_signed(neighbor.down) else {
                continue;
            };
            if near_row >= self.before.height() {
                continue;
            }
            let Some((near_phase, inside, first)) = self.reach(phase, neighbor.right) else {
                continue;
            };
            let near = &self.before.get(near_row, near_phase)[first..];
            let centers = &centers[inside.clone()];
            let totals = &mut self.totals[inside];
            for ((total, center), near) in totals.iter_mut().zip(centers).zip(near) {
                let difference = near - center;
                let weight = neighbor.weight * fade(difference * difference * total.compare);
                total.values += weight * near;
                total.weights += weight;
            }
        }
        for (to, total) in to.iter_mut().skip(phase).step_by(TILE).zip(&self.totals) {
            *to = total.values / total.weights;
        }
    }

    /// Where the neighbors `right` of the pixels at `phase` are: how far into their group of six, which of the
    /// pixels have such a neighbor in the image, and the group of the first one's.
    fn reach(&self, phase: usize, right: isize) -> Option<(usize, Range<usize>, usize)> {
        let tile = TILE as isize;
        let column = phase as isize + right;
        let near_phase = column.rem_euclid(tile) as usize;
        let groups = column.div_euclid(tile);
        if near_phase >= self.before.width {
            return None;
        }
        let count = (self.before.width - phase).div_ceil(TILE) as isize;
        let near_count = (self.before.width - near_phase).div_ceil(TILE) as isize;
        let start = (-groups).max(0);
        let end = count.min(near_count - groups);
        (start < end).then(|| {
            let inside = start as usize..end as usize;
            (near_phase, inside, (start + groups) as usize)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::noise::tests::{known, record};
    use crate::sensor::tests::x_trans;
    use crate::sensor::{Crop, FilterLayout};

    /// The variance for each signal, and without light.
    const NOISE: [f32; 2] = [2.0, 50.0];

    const CROP: Crop = Crop {
        top: 3,
        left: 1,
        width: 100,
        height: 90,
    };

    /// Values of a crop after the step with this amount.
    fn reduce(
        values: &[f32],
        crop: Crop,
        layout: &FilterLayout,
        amount: f32,
    ) -> Result<Vec<f32>, Box<dyn Error>> {
        let mosaic = Mosaic {
            values,
            crop,
            layout,
        };
        Ok(NoiseReduction::new(1, amount)?.apply(&mosaic, &known(NOISE), &Workers::all())?)
    }

    /// The mean and the standard deviation of numbers.
    fn mean_and_spread(values: &[f32]) -> (f32, f32) {
        let count = values.len() as f32;
        let mean = values.iter().sum::<f32>() / count;
        let squares = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>();
        (mean, (squares / count).sqrt())
    }

    #[test]
    fn test_new_checks_the_version_and_the_range() -> Result<(), Box<dyn Error>> {
        let step = NoiseReduction::new(1, 0.4)?;
        assert_eq!((step.version(), step.amount()), (1, 0.4));
        assert!(NoiseReduction::new(1, 1.0).is_ok());
        let result = NoiseReduction::new(2, 0.4);
        assert_eq!(result, Err(EditError::UnknownVersion(2)));
        for amount in [-0.01, 1.01, f32::NAN] {
            let result = NoiseReduction::new(1, amount);
            assert!(matches!(result, Err(EditError::OutOfRange { .. })));
        }
        Ok(())
    }

    #[test]
    fn test_default_is_the_newest_version_and_does_nothing() {
        let default = NoiseReduction::default();
        assert_eq!(NoiseReduction::VERSIONS.last(), Some(&default.version()));
        assert_eq!(NoiseReduction::new(1, 0.0), Ok(default));
    }

    #[test]
    fn test_apply_calms_flat_areas_without_mixing_colors() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let flat = [300.0, 2000.0, 50.0];
        let values = record(CROP, &layout, NOISE, |_, _, color| flat[color]);
        let [half, whole] = [0.5, 1.0].map(|amount| reduce(&values, CROP, &layout, amount));
        let (half, whole) = (half?, whole?);
        for (color, signal) in flat.into_iter().enumerate() {
            let of_color = |values: &[f32]| {
                let values = values.iter().enumerate().filter(|(at, _)| {
                    let (row, column) = (at / CROP.width, at % CROP.width);
                    layout.color(CROP.top + row, CROP.left + column) as usize == color
                });
                mean_and_spread(&values.map(|(_, value)| *value).collect::<Vec<f32>>())
            };
            let [before, half, whole] = [&values, &half, &whole].map(|values| of_color(values));
            assert!(half.1 < 0.8 * before.1, "{color}: {half:?}, {before:?}");
            assert!(whole.1 < 0.5 * before.1, "{color}: {whole:?}, {before:?}");
            // Another color would be far more than this away.
            for (mean, _) in [half, whole] {
                assert!((mean - signal).abs() < 0.4 * before.1, "{color}: {mean}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_keeps_the_contrast_of_a_strong_edge() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let edge = CROP.width / 2;
        let signal = |_, column: usize, _| if column < edge { 200.0 } else { 2000.0 };
        let values = record(CROP, &layout, NOISE, signal);
        let reduced = reduce(&values, CROP, &layout, 1.0)?;
        // The columns on both sides of it.
        let column = |values: &[f32], column: usize| {
            let values = values.iter().skip(column).step_by(CROP.width);
            mean_and_spread(&values.copied().collect::<Vec<f32>>()).0
        };
        let contrast = |values: &[f32]| column(values, edge) - column(values, edge - 1);
        let kept = contrast(&reduced) / contrast(&values);
        assert!((kept - 1.0).abs() < 0.02, "{kept}");
        Ok(())
    }

    /// The step as it is defined, one pixel after another.
    fn defined(values: &[f32], crop: Crop, layout: &FilterLayout, amount: f32) -> Vec<f32> {
        let color = |row, column| layout.color(crop.top + row, crop.left + column);
        let places = (0..values.len()).map(|at| (at / crop.width, at % crop.width));
        places
            .clone()
            .map(|(row, column)| {
                let center = values[row * crop.width + column];
                let variance = NOISE[0] * center.max(0.0) + NOISE[1];
                let (mut sum, mut weights) = (0.0, 0.0);
                for (near_row, near_column) in places.clone() {
                    let (down, right) = (near_row.abs_diff(row), near_column.abs_diff(column));
                    let squared = (down * down + right * right) as f32;
                    if squared <= 25.0 && color(near_row, near_column) == color(row, column) {
                        let near = values[near_row * crop.width + near_column];
                        let compared =
                            (near - center).powi(2) / (variance * (2.5 * amount).powi(2));
                        let weight = (-squared / 12.5).exp() * fade(compared);
                        sum += weight * near;
                        weights += weight;
                    }
                }
                sum / weights
            })
            .collect()
    }

    #[test]
    fn test_apply_follows_the_definition_for_every_size_and_start() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        for (at, (width, height)) in [(3, 3), (4, 9), (12, 5), (13, 17), (23, 14)]
            .into_iter()
            .enumerate()
        {
            let crop = Crop {
                top: at,
                left: 5 - at,
                width,
                height,
            };
            // Shading, an edge, and values below 0.
            let signal = |row: usize, column: usize, color: usize| {
                let edge = if column > 7 { 300.0 } else { 0.0 };
                (row * 4 + color * 20) as f32 + edge
            };
            let values = record(crop, &layout, NOISE, signal);
            for amount in [0.3, 1.0] {
                let reduced = reduce(&values, crop, &layout, amount)?;
                let defined = defined(&values, crop, &layout, amount);
                for (value, expected) in reduced.iter().zip(defined) {
                    let error = (value - expected).abs();
                    assert!(error < 1e-3, "{width} x {height}: {value}, not {expected}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_with_a_tiny_amount_changes_nothing() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let values = record(CROP, &layout, NOISE, |_, _, _| 100.0);
        // Equal values stay, whatever the weights, but for rounding.
        for amount in [1e-3, 1e-20, 1e-40] {
            for (value, before) in reduce(&values, CROP, &layout, amount)?.iter().zip(&values) {
                assert!((value - before).abs() < 1e-3, "{value}, not {before}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_fade_is_smooth_and_never_0() {
        assert_eq!(fade(0.0), 1.0);
        let mut before = 1.0;
        for step in 1..400 {
            let x = step as f32 / 20.0;
            let weight = fade(x);
            assert!(weight < before, "{x}");
            assert!((weight - (-x).exp()).abs() < 0.005, "{x}: {weight}");
            before = weight;
        }
        for x in [1e3, 1e10, f32::MAX, f32::INFINITY] {
            assert!(fade(x) > 0.0, "{x}");
        }
    }
}
