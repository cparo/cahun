//! How strong the noise in a photo is, measured from the photo itself.

use crate::demosaic::Mosaic;
use crate::error::Abandoned;
use crate::sensor::{FilterColor, TILE};
use crate::workers::Workers;

/// The rows and columns of each area that is measured.
const AREA: usize = 48;

/// Areas with a green value above this share of a full pixel are left out, as clipping hides noise.
const BRIGHTEST: f32 = 0.8;

/// Areas this much darker than a full pixel, in stops, or more are all compared with each other. They are
/// nearly black.
const DARKEST_STOPS: f64 = 10.0;

/// The fewest areas of about the same brightness that say anything about the noise there.
const FEWEST_AREAS: usize = 40;

/// The share of the areas of about the same brightness that is taken to be smooth.
const SMOOTH_SHARE: f64 = 0.1;

/// A tenth of normally distributed numbers are at least this many standard deviations below their mean.
const LOWEST_TENTH: f64 = 1.2816;

/// The variance that rounding to whole numbers alone gives. Values with less hold no noise to measure.
const ROUNDING: f64 = 1.0 / 12.0;

/// How often the smooth areas are picked again, with the noise found before.
const REFINEMENTS: usize = 3;

/// The power of how far the variance at a brightness is above the line, by which it is trusted less.
const DISTRUST: i32 = 4;

/// The noise of a photo's sensor values. All colors share it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    /// How much the variance grows with the signal.
    per_signal: f64,
    /// The variance without any light.
    dark: f64,
}

impl Noise {
    /// Measures the noise of sensor values with the black level subtracted, which are still in the units the
    /// camera recorded. A full pixel has the value `full`. `None` if it cannot be measured: where the image is
    /// too small, nearly all clipped or without noise, has too few brightnesses to show how the noise follows
    /// them, or the layout has no 2x2 blocks of green.
    ///
    /// The image is divided into areas of 48 x 48 pixels, which are grouped by brightness. What varies least in
    /// each group is smooth, so that its variance is that of the noise.
    pub fn measure(
        mosaic: &Mosaic<'_>,
        full: f32,
        workers: &Workers,
    ) -> Result<Option<Self>, Abandoned> {
        let blocks = green_blocks(mosaic);
        let areas = measure_areas(mosaic, &blocks, full, workers)?;
        Ok(Self::from_areas(areas, blocks.len(), full))
    }

    /// The noise, given the areas and how many green blocks a tile has.
    fn from_areas(mut areas: Vec<Area>, blocks: usize, full: f32) -> Option<Self> {
        // Each block of 4 values has 3 independent deviations from its mean.
        let deviations = 3 * blocks * (AREA / TILE).pow(2);
        // The smoothest areas are partly those whose noise happens to be low.
        let happens_to_be = 1.0 - LOWEST_TENTH * (2.0 / deviations as f64).sqrt();

        let darkest = f64::from(full) * (-DARKEST_STOPS).exp2();
        let half_stop = |area: &Area| (2.0 * (area.signal / darkest).max(1.0).log2()).floor();
        areas.sort_by(|a, b| a.signal.total_cmp(&b.signal));
        let mut groups: Vec<&mut [Area]> = areas
            .chunk_by_mut(|a, b| half_stop(a) == half_stop(b))
            .filter(|group| group.len() >= FEWEST_AREAS)
            .collect();
        let near_black = groups
            .first()
            .is_some_and(|group| half_stop(&group[0]) == 0.0);

        // At first, areas in a group are compared as if its signal were the same everywhere.
        let mut noise = Self {
            per_signal: 0.0,
            dark: 1.0,
        };
        for round in 0..=REFINEMENTS {
            let smooth: Vec<Area> = groups
                .iter_mut()
                .map(|group| {
                    let relative = |area: &Area| area.variance / noise.at(area.signal);
                    group.sort_by(|a, b| relative(a).total_cmp(&relative(b)));
                    let area = group[(SMOOTH_SHARE * group.len() as f64) as usize];
                    Area {
                        variance: area.variance / happens_to_be,
                        ..area
                    }
                })
                .collect();
            // Where a brightness has no smooth areas, detail adds to the noise. What is above the line found
            // before therefore counts less.
            let trust = |area: &Area| match round {
                0 => 1.0,
                _ => (noise.at(area.signal) / area.variance)
                    .min(1.0)
                    .powi(DISTRUST),
            };
            let trusts: Vec<f64> = smooth.iter().map(trust).collect();
            noise = Self::fit(&smooth, &trusts, near_black)?;
        }
        Some(noise)
    }

    /// The variance of values around this signal. A signal below 0 counts as 0. Never 0.
    pub fn variance(&self, signal: f32) -> f32 {
        self.at(f64::from(signal)) as f32
    }

    fn at(&self, signal: f64) -> f64 {
        self.per_signal * signal.max(0.0) + self.dark
    }

    /// The line closest to the variances of these areas, by the squares of the relative errors times how much
    /// to trust each area. Without a line that rises, the variance is taken to be the same everywhere if some
    /// areas are nearly black. If none are, this gives `None`, as it would be far too much for shadows.
    fn fit(areas: &[Area], trusts: &[f64], near_black: bool) -> Option<Self> {
        let sum = |term: fn(&Area) -> f64| -> f64 {
            let pairs = areas.iter().zip(trusts);
            pairs
                .map(|(a, trust)| trust * term(a) / (a.variance * a.variance))
                .sum()
        };
        let weights = sum(|_| 1.0);
        let signals = sum(|a| a.signal);
        let variances = sum(|a| a.variance);
        let squares = sum(|a| a.signal * a.signal);
        let products = sum(|a| a.signal * a.variance);
        let flat = near_black.then_some(Self {
            per_signal: 0.0,
            dark: variances / weights,
        });
        if areas.len() < 2 {
            return flat;
        }
        let determinant = squares * weights - signals * signals;
        let per_signal = (products * weights - signals * variances) / determinant;
        let dark = (squares * variances - signals * products) / determinant;
        // Written so that it also rejects NaN.
        if !(per_signal > 0.0 && dark.is_finite()) {
            return flat;
        }
        if dark >= ROUNDING {
            return Some(Self { per_signal, dark });
        }
        Some(Self {
            per_signal: ((products - ROUNDING * signals) / squares).max(0.0),
            dark: ROUNDING,
        })
    }
}

/// What was measured in one area.
#[derive(Clone, Copy)]
struct Area {
    /// The mean of its green values.
    signal: f64,
    /// The variance of green values around the mean of their block.
    variance: f64,
}

/// The places in a tile of the image where a 2x2 block of green pixels starts.
fn green_blocks(mosaic: &Mosaic<'_>) -> Vec<(usize, usize)> {
    let green = FilterColor::Green as usize;
    let places = (0..TILE * TILE).map(|at| (at / TILE, at % TILE));
    places
        .filter(|(row, column)| {
            (0..4).all(|at| mosaic.color(row + at / 2, column + at % 2) == green)
        })
        .collect()
}

/// Measures every area that has noise and is not too bright. They are always in the same order.
fn measure_areas(
    mosaic: &Mosaic<'_>,
    blocks: &[(usize, usize)],
    full: f32,
    workers: &Workers,
) -> Result<Vec<Area>, Abandoned> {
    let (height, width) = (mosaic.crop.height, mosaic.crop.width);
    // Blocks that start in an area's last row or column reach one pixel further.
    let starts = |length: usize| (0..length.saturating_sub(AREA)).step_by(AREA);
    let rows = workers.collect(starts(height).len(), |row| -> Vec<Area> {
        starts(width)
            .filter_map(|left| measure_area(mosaic, blocks, (row * AREA, left), BRIGHTEST * full))
            .filter(|area| area.variance > ROUNDING)
            .collect()
    })?;
    Ok(rows.concat())
}

/// Measures the area that starts at this row and column. `None` if it has no blocks or a value in them is
/// above `limit`.
fn measure_area(
    mosaic: &Mosaic<'_>,
    blocks: &[(usize, usize)],
    (top, left): (usize, usize),
    limit: f32,
) -> Option<Area> {
    let width = mosaic.crop.width;
    let (mut count, mut signal, mut squares) = (0.0, 0.0, 0.0);
    for tile in 0..(AREA / TILE).pow(2) {
        let row = top + tile / (AREA / TILE) * TILE;
        let column = left + tile % (AREA / TILE) * TILE;
        for (down, right) in blocks {
            let at = (row + down) * width + column + right;
            let values = [at, at + 1, at + width, at + width + 1].map(|at| mosaic.values[at]);
            if values.iter().any(|value| *value > limit) {
                return None;
            }
            // Patent condition (ADR-0101): noise is the spread of values around their mean. It is never
            // measured from differences between pixels, nor taken from ISO or gain.
            let values = values.map(f64::from);
            let mean = values.iter().sum::<f64>() / 4.0;
            squares += values.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
            signal += mean;
            count += 1.0;
        }
    }
    (count > 0.0).then_some(Area {
        signal: signal / count,
        variance: squares / (3.0 * count),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;

    use super::*;
    use crate::sensor::tests::x_trans;
    use crate::sensor::{Crop, FilterLayout};

    /// The value of a full pixel.
    const FULL: f32 = 16000.0;

    /// A crop that does not start at the corner of a tile, large enough for 820 areas.
    const CROP: Crop = Crop {
        top: 5,
        left: 2,
        width: 970,
        height: 1980,
    };

    /// Noise of this variance for each signal, and without light.
    pub(crate) fn known([per_signal, dark]: [f32; 2]) -> Noise {
        Noise {
            per_signal: f64::from(per_signal),
            dark: f64::from(dark),
        }
    }

    /// Normally distributed numbers with a mean of 0 and a variance of 1, always the same ones.
    pub(crate) fn normal(count: usize) -> Vec<f32> {
        let mut state = 1_u64;
        let mut uniform = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mixed = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1 << 24) as f32
        };
        // The sum of 12 uniform numbers is close to it.
        (0..count)
            .map(|_| (0..12).map(|_| uniform()).sum::<f32>() - 6.0)
            .collect()
    }

    /// What a sensor records of `signal`, which is given for each row, column and color, with noise of the
    /// variance `per_signal` x signal + `dark`. Like a camera's, the values are whole numbers.
    pub(crate) fn record(
        crop: Crop,
        layout: &FilterLayout,
        [per_signal, dark]: [f32; 2],
        signal: impl Fn(usize, usize, usize) -> f32,
    ) -> Vec<f32> {
        let noise = normal(crop.width * crop.height).into_iter().enumerate();
        noise
            .map(|(at, noise)| {
                let (row, column) = (at / crop.width, at % crop.width);
                let color = layout.color(crop.top + row, crop.left + column) as usize;
                let signal = signal(row, column, color);
                (signal + noise * (per_signal * signal + dark).sqrt()).round()
            })
            .collect()
    }

    /// Measures the noise of what a sensor records of `signal`.
    fn measure(
        crop: Crop,
        noise: [f32; 2],
        signal: impl Fn(usize, usize, usize) -> f32,
    ) -> Result<Option<Noise>, Box<dyn Error>> {
        let layout = x_trans()?;
        let mosaic = Mosaic {
            values: &record(crop, &layout, noise, signal),
            crop,
            layout: &layout,
        };
        Ok(Noise::measure(&mosaic, FULL, &Workers::all())?)
    }

    /// Smooth shading from a signal of 40 at the left to 6000 at the right, where red and blue differ.
    fn shading(_row: usize, column: usize, color: usize) -> f32 {
        let green = 40.0 * 150.0_f32.powf(column as f32 / CROP.width as f32);
        green * [0.4, 1.0, 0.7][color]
    }

    /// Checks that the variance is as expected at every signal, to within this share.
    fn assert_close(noise: &Noise, [per_signal, dark]: [f32; 2], tolerance: f32) {
        for signal in [0.0, 50.0, 1000.0, 10_000.0] {
            let expected = per_signal * signal + dark;
            let ratio = noise.variance(signal) / expected;
            assert!(
                (ratio - 1.0).abs() < tolerance,
                "{ratio} at {signal}: {noise:?}"
            );
        }
    }

    #[test]
    fn test_measure_finds_known_noise_over_smooth_shading() -> Result<(), Box<dyn Error>> {
        for known in [[0.6, 20.0], [5.0, 100.0], [19.0, 1200.0]] {
            let noise = measure(CROP, known, shading)?.ok_or("not measured")?;
            // To within 10% of the variance, which is 5% of the noise.
            assert_close(&noise, known, 0.1);
        }
        Ok(())
    }

    #[test]
    fn test_measure_finds_known_noise_in_flat_areas() -> Result<(), Box<dyn Error>> {
        // Four flat bands.
        let bands = |row: usize, _, _| [40.0, 300.0, 2000.0, 9000.0][row * 4 / CROP.height];
        for known in [[0.6, 20.0], [5.0, 100.0]] {
            let noise = measure(CROP, known, bands)?.ok_or("not measured")?;
            assert_close(&noise, known, 0.1);
        }
        Ok(())
    }

    #[test]
    fn test_measure_is_not_misled_by_detail() -> Result<(), Box<dyn Error>> {
        // Strong detail in most of the image at every brightness, and everywhere at some.
        let detailed = |row: usize, column: usize, color| {
            let signal = shading(row, column, color);
            let only_detail = (500..620).contains(&column);
            let rough = row > CROP.height / 4 || only_detail;
            signal
                * if rough && (row + column / 2) % 3 == 0 {
                    1.5
                } else {
                    1.0
                }
        };
        let known = [5.0, 100.0];
        let noise = measure(CROP, known, detailed)?.ok_or("not measured")?;
        // Some detail is left in the result: up to 15% of the variance.
        assert_close(&noise, known, 0.15);
        Ok(())
    }

    #[test]
    fn test_measure_takes_the_noise_of_a_black_photo_for_all() -> Result<(), Box<dyn Error>> {
        let dark = measure(CROP, [5.0, 400.0], |_, _, _| 0.0)?.ok_or("not measured")?;
        assert_close(&dark, [0.0, 400.0], 0.05);
        // One brighter tone does not tell how much noise there is in shadows.
        assert_eq!(measure(CROP, [5.0, 400.0], |_, _, _| 500.0)?, None);
        Ok(())
    }

    #[test]
    fn test_measure_gives_none_when_there_is_nothing_to_measure() -> Result<(), Box<dyn Error>> {
        let noise = [5.0, 100.0];
        // No noise, and everything too bright.
        let tones = |row, _, _| if row < CROP.height / 2 { 100.0 } else { 500.0 };
        let bright = |row, column, color| tones(row, column, color) + 14_000.0;
        assert!(measure(CROP, noise, tones)?.is_some());
        assert_eq!(measure(CROP, [0.0; 2], tones)?, None);
        assert_eq!(measure(CROP, noise, bright)?, None);
        for (width, height) in [(3, 3), (48, 48), (970, 100)] {
            let small = Crop {
                width,
                height,
                ..CROP
            };
            let halves = |row, _, _| if row < height / 2 { 100.0 } else { 500.0 };
            assert_eq!(measure(small, noise, halves)?, None);
        }
        // No 2x2 blocks of green.
        let colors = [FilterColor::Red, FilterColor::Green, FilterColor::Blue];
        let diagonal = std::array::from_fn(|r| std::array::from_fn(|c| colors[(r + c) % 3]));
        let layout = FilterLayout::new(diagonal)?;
        let mosaic = Mosaic {
            values: &record(CROP, &layout, noise, tones),
            crop: CROP,
            layout: &layout,
        };
        assert_eq!(Noise::measure(&mosaic, FULL, &Workers::all())?, None);
        Ok(())
    }

    #[test]
    fn test_variance_takes_a_negative_signal_for_0() {
        let noise = known([2.0, 3.0]);
        assert_eq!(noise.variance(-50.0), 3.0);
        assert_eq!(noise.variance(0.0), 3.0);
        assert_eq!(noise.variance(10.0), 23.0);
    }

    #[test]
    fn test_fit_never_goes_below_rounding() -> Result<(), Box<dyn Error>> {
        let area = |signal, variance| Area { signal, variance };
        let fit = |areas: &[Area]| Noise::fit(areas, &vec![1.0; areas.len()], true);
        // The line through these is below 0 without light.
        let steep = fit(&[area(100.0, 10.0), area(200.0, 40.0)]).ok_or("no fit")?;
        assert_eq!(steep.dark, ROUNDING);
        assert!(steep.per_signal > 0.1 && steep.per_signal < 0.2);
        // Noise does not fall with light.
        let falling = fit(&[area(100.0, 40.0), area(200.0, 20.0)]).ok_or("no fit")?;
        assert_eq!(falling.per_signal, 0.0);
        assert!(falling.dark > 20.0 && falling.dark < 40.0);
        let falling = [area(100.0, 40.0), area(200.0, 20.0)];
        assert_eq!(Noise::fit(&falling, &[1.0; 2], false), None);
        assert_eq!(Noise::fit(&[], &[], false), None);
        Ok(())
    }
}
