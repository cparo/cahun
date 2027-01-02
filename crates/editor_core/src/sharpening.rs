//! The sharpening edit.
//!
//! Lightness is split into five scales of detail with an à trous wavelet transform: it is smoothed again
//! and again, over twice the distance each time, and what each smoothing takes away is one scale. A
//! stronger copy of that detail is added back to the image.
//!
//! The patent conditions of ADR-0090 are named below at the code they govern. Changing any of that needs a
//! person's approval (`docs/architecture/editing.md` "Sharpening").

use crate::error::{Abandoned, EditError};
use crate::image::{Image, Oklab};
use crate::near_black::color_share;
use crate::setting::NumberSetting;
use crate::workers::{ROWS, Workers};

/// What the noise threshold and the detail limit are multiplied by at each scale, finest first. It is how
/// much plain noise weakens from scale to scale.
///
/// Patent condition (ADR-0090): these are fixed numbers, the same for every photo.
const SCALE_FACTORS: [f32; 5] = [1.0, 0.224, 0.096, 0.045, 0.022];

/// How far apart the pixels are that make up each scale at full size, finest first.
const STEPS: [usize; SCALE_FACTORS.len()] = [1, 2, 4, 8, 16];

/// How many steps the smoothing of a scale reaches, to each side.
const REACH: usize = 2;

/// How quickly the strength falls away from the detail size, in scales.
const SPREAD: f32 = 0.8;

/// The settings of a sharpening edit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SharpeningSettings {
    /// How much detail is added.
    pub amount: f32,
    /// The scale that is sharpened most, counted from 0 for the finest. Each step of 1 doubles the size.
    pub detail_size: f32,
    /// How strong detail must be to be sharpened, in hundredths of Oklab lightness at the finest scale.
    pub noise_threshold: f32,
    /// Where the detail added levels off, in the same unit.
    pub detail_limit: f32,
}

impl Default for SharpeningSettings {
    fn default() -> Self {
        Self {
            amount: Sharpening::AMOUNT.default,
            detail_size: Sharpening::DETAIL_SIZE.default,
            noise_threshold: Sharpening::NOISE_THRESHOLD.default,
            detail_limit: Sharpening::DETAIL_LIMIT.default,
        }
    }
}

/// An edit that makes fine and larger detail stand out more, without changing hue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sharpening {
    version: u32,
    settings: SharpeningSettings,
}

impl Sharpening {
    /// The versions of this edit, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// How much detail is added.
    pub const AMOUNT: NumberSetting = NumberSetting {
        min: 0.0,
        max: 8.0,
        default: 1.75,
    };

    /// The scale that is sharpened most.
    pub const DETAIL_SIZE: NumberSetting = NumberSetting {
        min: 0.0,
        max: 3.0,
        default: 0.5,
    };

    /// How strong detail must be to be sharpened.
    pub const NOISE_THRESHOLD: NumberSetting = NumberSetting {
        min: 0.0,
        max: 8.0,
        default: 2.0,
    };

    /// Where the detail added levels off.
    pub const DETAIL_LIMIT: NumberSetting = NumberSetting {
        min: 0.5,
        max: 20.0,
        default: 8.0,
    };

    /// A sharpening edit of this version, with these settings.
    ///
    /// # Errors
    ///
    /// When there is no such version, or a setting is out of range.
    pub fn new(version: u32, settings: SharpeningSettings) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        Self::AMOUNT.check(settings.amount)?;
        Self::DETAIL_SIZE.check(settings.detail_size)?;
        Self::NOISE_THRESHOLD.check(settings.noise_threshold)?;
        Self::DETAIL_LIMIT.check(settings.detail_limit)?;
        Ok(Self { version, settings })
    }

    /// Which version of the edit this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// The settings.
    pub fn settings(&self) -> SharpeningSettings {
        self.settings
    }

    /// The image with this edit applied. No value is limited.
    ///
    /// For the quick preview, `image` is a reduced one, each of whose pixels is `reduction` pixels of the
    /// full-size image wide and high. Scales too fine for it are then left out. Otherwise `reduction` is 1.
    pub(crate) fn apply(
        &self,
        image: Image<Oklab>,
        reduction: f32,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        if self.settings.amount == 0.0 {
            return Ok(image);
        }
        let added = self.added_lightness(&image, reduction, workers)?;
        image.map_with(&added, workers, change)
    }

    /// How far this edit looks ([`EditKind::margin`](crate::edit::EditKind::margin)). Each scale is smoothed from the
    /// one before, so what they reach adds up.
    pub(crate) fn margin(reduction: f32) -> usize {
        let steps = STEPS.map(|step| reduced_step(step, reduction));
        steps.into_iter().flatten().map(|step| REACH * step).sum()
    }

    /// How much lightness to add to each pixel.
    ///
    /// Patent condition (ADR-0090): this reads the one image it is given. An image reduced for the quick
    /// preview must never be compared or combined with the full-size one. Only the number `reduction` may come
    /// from that.
    fn added_lightness(
        &self,
        image: &Image<Oklab>,
        reduction: f32,
        workers: &Workers,
    ) -> Result<Vec<f32>, Abandoned> {
        let width = image.width();
        let mut smoothed = vec![0.0; image.pixels().len()];
        workers.share_runs(&mut smoothed, |first, run| {
            for (lightness, [l, ..]) in run.iter_mut().zip(&image.pixels()[first..]) {
                *lightness = *l;
            }
        })?;
        let mut smoother = vec![0.0; smoothed.len()];
        let mut added = vec![0.0; smoothed.len()];
        let steps = STEPS.map(|step| reduced_step(step, reduction));
        for (scale, step) in self.scales().iter().zip(steps) {
            let Some(step) = step else { continue };
            let smoothing = Smoothing {
                values: &smoothed,
                width,
                step,
            };
            // Each row depends only on `smoothed`, so rows may be calculated in any order.
            let pieces = smoother
                .chunks_mut(ROWS * width)
                .zip(added.chunks_mut(ROWS * width))
                .enumerate();
            workers.share(
                pieces,
                || smoothing.padded_row(),
                |padded, (piece, (smoother, added))| {
                    let rows = smoother
                        .chunks_exact_mut(width)
                        .zip(added.chunks_exact_mut(width));
                    for (row, (smoother, added)) in (piece * ROWS..).zip(rows) {
                        smoothing.write_row(row, padded, smoother);
                        let before = &smoothed[row * width..][..width];
                        for ((added, before), after) in added.iter_mut().zip(before).zip(smoother) {
                            *added += scale.added(before - *after);
                        }
                    }
                },
            )?;
            std::mem::swap(&mut smoothed, &mut smoother);
        }
        Ok(added)
    }

    /// What is done to the detail of each scale, finest first.
    fn scales(&self) -> [Scale; SCALE_FACTORS.len()] {
        let settings = &self.settings;
        std::array::from_fn(|number| {
            let distance = number as f32 - settings.detail_size;
            let weight = (-distance * distance / (2.0 * SPREAD * SPREAD)).exp();
            let unit = SCALE_FACTORS[number] / 100.0;
            Scale {
                strength: settings.amount * weight,
                // Patent condition (ADR-0090): the threshold comes only from the setting and fixed numbers,
                // never from noise measured in the photo or from the noise reduction step.
                threshold: settings.noise_threshold * unit,
                limit: settings.detail_limit * unit,
            }
        })
    }
}

/// The newest version, with every setting at its default.
impl Default for Sharpening {
    fn default() -> Self {
        Self {
            version: 1,
            settings: SharpeningSettings::default(),
        }
    }
}

/// What is done to the detail of one scale.
#[derive(Debug, Clone, Copy)]
struct Scale {
    /// How much of the detail above the threshold is added.
    strength: f32,
    /// Detail up to this is left alone.
    threshold: f32,
    /// What is added stays below this, times the strength.
    limit: f32,
}

impl Scale {
    /// How much lightness to add for this detail.
    fn added(&self, detail: f32) -> f32 {
        // Patent condition (ADR-0090): the threshold and the limit are applied by this formula at each
        // pixel, never through a stored table of results, even for speed.
        let excess = (detail.abs() - self.threshold).max(0.0);
        let limited = excess / (1.0 + excess / self.limit);
        (self.strength * limited).copysign(detail)
    }
}

/// How far apart the pixels that make up a scale are in an image reduced by this factor, if they are `step`
/// apart at full size. `None` for a scale too fine for the reduced image.
///
/// Patent condition (ADR-0090): a scale that a reduced image cannot hold is left out. What it would add is never
/// taken from the full-size image.
fn reduced_step(step: usize, reduction: f32) -> Option<usize> {
    /// The closest that they may be before rounding. Any closer, and two scales could be rounded to the same.
    const CLOSEST: f32 = 0.75;
    let reduced = step as f32 / reduction;
    (reduced >= CLOSEST).then(|| reduced.round() as usize)
}

/// Smoothing with the kernel `[1, 4, 6, 4, 1] / 16`, down and then across, over values that are `step`
/// pixels apart.
struct Smoothing<'a> {
    values: &'a [f32],
    width: usize,
    step: usize,
}

impl Smoothing<'_> {
    /// Space for a row, with what the kernel reaches on either side.
    fn padded_row(&self) -> Vec<f32> {
        vec![0.0; self.width + 2 * REACH * self.step]
    }

    /// Smooths one row into `output`. What `padded` holds before does not matter.
    fn write_row(&self, row: usize, padded: &mut [f32], output: &mut [f32]) {
        let Self {
            values,
            width,
            step,
        } = *self;
        let edge = REACH * step;
        let height = values.len() / width;
        let rows = [0, step, edge, 3 * step, 4 * step]
            .map(|offset| &values[mirrored(row + offset, edge, height) * width..][..width]);
        smooth(rows, &mut padded[edge..][..width]);
        for outside in (0..edge).chain(edge + width..width + 2 * edge) {
            padded[outside] = padded[edge + mirrored(outside, edge, width)];
        }
        let columns = [0, step, edge, 3 * step, 4 * step].map(|offset| &padded[offset..][..width]);
        smooth(columns, output);
    }
}

/// The place in a row or column of `count` values that stands in for the one at `place - before`, which may
/// be outside it. Values are mirrored at the first and the last, which are not repeated.
fn mirrored(place: usize, before: usize, count: usize) -> usize {
    // The mirrored values repeat after this many.
    let period = (2 * (count - 1)).max(1);
    let within = (place + before * (period - 1)) % period;
    within.min(period - within)
}

/// Applies the kernel to every five values at the same place.
fn smooth(values: [&[f32]; 5], output: &mut [f32]) {
    let [far_before, before, center, after, far_after] = values;
    let near = before.iter().zip(after);
    let far = far_before.iter().zip(far_after);
    for (((output, center), near), far) in output.iter_mut().zip(center).zip(near).zip(far) {
        // Adding up differences from the center leaves even areas exactly as they were.
        let near = (near.0 - center) + (near.1 - center);
        let far = (far.0 - center) + (far.1 - center);
        *output = center + (4.0 * near + far) / 16.0;
    }
}

/// A pixel with this much lightness added. Its color follows in proportion, except close to black.
fn change([old, a, b]: [f32; 3], added: f32) -> [f32; 3] {
    let new = old + added;
    let share = color_share(old);
    if share == 0.0 {
        return [new, a, b];
    }
    // Lightness below 0 has no color to keep. A negative ratio would give the opposite hue.
    let ratio = (new / old).max(0.0);
    let factor = 1.0 + share * (ratio - 1.0);
    [new, a * factor, b * factor]
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::color::srgb_from_oklab;

    /// Strong settings that sharpen every scale.
    const STRONG: SharpeningSettings = SharpeningSettings {
        amount: 8.0,
        detail_size: 1.5,
        noise_threshold: 0.0,
        detail_limit: 20.0,
    };

    /// An image `width` pixels wide with the color that `pixel` gives for each row and column.
    fn image(
        [width, height]: [usize; 2],
        pixel: impl Fn(usize, usize) -> [f32; 3],
    ) -> Result<Image<Oklab>, Box<dyn Error>> {
        let places = (0..width * height).map(|at| (at / width, at % width));
        let pixels = places.map(|(row, column)| pixel(row, column)).collect();
        Ok(Image::new(width, pixels).ok_or("no image")?)
    }

    /// A number from 0 to 1 that looks random, for each place.
    fn scattered(row: usize, column: usize) -> f32 {
        ((row * 7919 + column * 104_729 + row * column * 31) % 1009) as f32 / 1008.0
    }

    /// A dark and a bright half, both of one hue.
    fn edge(_row: usize, column: usize) -> [f32; 3] {
        let lightness = if column < 20 { 0.4 } else { 0.6 };
        [lightness, 0.2 * lightness, -0.1 * lightness]
    }

    fn sharpen(
        image: Image<Oklab>,
        settings: SharpeningSettings,
    ) -> Result<Image<Oklab>, Box<dyn Error>> {
        Ok(Sharpening::new(1, settings)?.apply(image, 1.0, &Workers::all())?)
    }

    /// What the edit must add to each lightness, written out as plainly as possible.
    fn expected_added(values: &[f64], width: usize, settings: SharpeningSettings) -> Vec<f64> {
        let height = values.len() / width;
        let inside = |mut place: i64, count: usize| {
            let last = count as i64 - 1;
            while last > 0 && !(0..=last).contains(&place) {
                place = if place < 0 { -place } else { 2 * last - place };
            }
            if last == 0 { 0 } else { place as usize }
        };
        let kernel = [(-2, 1.0), (-1, 4.0), (0, 6.0), (1, 4.0), (2, 1.0)];
        let mut smoothed = values.to_vec();
        let mut added = vec![0.0; values.len()];
        for (scale, factor) in [1.0, 0.224, 0.096, 0.045, 0.022].into_iter().enumerate() {
            let step = 1_i64 << scale;
            let mut smoother = vec![0.0; values.len()];
            for (at, smoother) in smoother.iter_mut().enumerate() {
                for (down, down_weight) in kernel {
                    for (across, across_weight) in kernel {
                        let row = inside((at / width) as i64 + down * step, height);
                        let column = inside((at % width) as i64 + across * step, width);
                        *smoother +=
                            smoothed[row * width + column] * down_weight * across_weight / 256.0;
                    }
                }
            }
            let distance = scale as f64 - f64::from(settings.detail_size);
            let weight = (-distance.powi(2) / (2.0 * 0.8 * 0.8)).exp();
            let threshold = f64::from(settings.noise_threshold) / 100.0 * factor;
            let limit = f64::from(settings.detail_limit) / 100.0 * factor;
            for ((added, before), after) in added.iter_mut().zip(&smoothed).zip(&smoother) {
                let detail = before - after;
                let excess = detail.abs() - threshold;
                if excess > 0.0 {
                    let amount = f64::from(settings.amount) * weight;
                    *added += detail.signum() * amount * excess / (1.0 + excess / limit);
                }
            }
            smoothed = smoother;
        }
        added
    }

    #[test]
    fn test_new_checks_the_version_and_every_range() -> Result<(), Box<dyn Error>> {
        let default = SharpeningSettings::default();
        assert_eq!(Sharpening::new(1, default)?, Sharpening::default());
        assert_eq!(
            Sharpening::VERSIONS.last(),
            Some(&Sharpening::default().version())
        );
        let sharpening = Sharpening::new(1, STRONG)?;
        assert_eq!((sharpening.version(), sharpening.settings()), (1, STRONG));
        let unknown = Sharpening::new(2, default);
        assert_eq!(unknown, Err(EditError::UnknownVersion(2)));
        type Set = fn(&mut SharpeningSettings, f32);
        let settings: [(Set, f32, f32); 4] = [
            (|s, value| s.amount = value, 0.0, 8.0),
            (|s, value| s.detail_size = value, 0.0, 3.0),
            (|s, value| s.noise_threshold = value, 0.0, 8.0),
            (|s, value| s.detail_limit = value, 0.5, 20.0),
        ];
        for (set, min, max) in settings {
            let with = |value| {
                let mut settings = default;
                set(&mut settings, value);
                Sharpening::new(1, settings)
            };
            assert!(with(min).is_ok() && with(max).is_ok());
            for value in [min - 0.01, max + 0.01, f32::NAN] {
                assert!(matches!(with(value), Err(EditError::OutOfRange { .. })));
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_matches_the_formula_written_out() -> Result<(), Box<dyn Error>> {
        let sizes = [[40, 37], [70, 3], [5, 2], [1, 9], [9, 1], [1, 1]];
        for size in sizes {
            for settings in [SharpeningSettings::default(), STRONG] {
                let original = image(size, |row, column| {
                    [0.2 + 0.6 * scattered(row, column), 0.0, 0.0]
                })?;
                let before: Vec<f64> = original.pixels().iter().map(|p| p[0].into()).collect();
                let expected = expected_added(&before, size[0], settings);
                let sharpened = sharpen(original, settings)?;
                for ((after, before), added) in sharpened.pixels().iter().zip(before).zip(expected)
                {
                    let error = (f64::from(after[0]) - before - added).abs();
                    assert!(error < 2e-6, "{size:?}: off by {error}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_changes_nothing_at_amount_0() -> Result<(), Box<dyn Error>> {
        let original = image([30, 20], |row, column| {
            let value = scattered(row, column);
            [2.0 * value - 0.5, value - 0.5, 0.1]
        })?;
        let settings = SharpeningSettings {
            amount: 0.0,
            ..STRONG
        };
        assert_eq!(sharpen(original.clone(), settings)?, original);
        Ok(())
    }

    #[test]
    fn test_apply_changes_nothing_in_a_flat_image() -> Result<(), Box<dyn Error>> {
        for lightness in [-0.1, 0.0, 0.05, 0.123_456_79, 0.7, 1.9] {
            let flat = image([40, 40], |_, _| [lightness, 0.1, -0.2])?;
            assert_eq!(sharpen(flat.clone(), STRONG)?, flat);
        }
        Ok(())
    }

    #[test]
    fn test_apply_leaves_detail_below_the_threshold() -> Result<(), Box<dyn Error>> {
        // The coarser scales of scattered dots this faint are far below their thresholds too.
        let faint = image([64, 64], |row, column| {
            let dot = (row % 8, column % 8) == (4, 4);
            [if dot { 0.52 } else { 0.5 }, 0.05, 0.05]
        })?;
        assert_eq!(
            sharpen(faint.clone(), SharpeningSettings::default())?,
            faint
        );
        let lower = SharpeningSettings {
            noise_threshold: 0.5,
            ..SharpeningSettings::default()
        };
        assert_ne!(sharpen(faint.clone(), lower)?, faint);
        Ok(())
    }

    #[test]
    fn test_added_starts_at_the_threshold_and_levels_off_at_the_limit() {
        let scale = Sharpening::default().scales()[0];
        for detail in [0.0, 0.01, -0.01, 0.02, -0.02] {
            assert_eq!(scale.added(detail), 0.0, "{detail}");
        }
        // With as much above the threshold as the limit, half the limit is added.
        let half = scale.strength * 0.04;
        assert!((scale.added(0.1) - half).abs() < 1e-6);
        assert_eq!(scale.added(-0.1), -scale.added(0.1));
        let most = scale.strength * 0.08;
        let strong = [0.1, 0.5, 1.0, 10.0, 1e6].map(|detail| scale.added(detail));
        assert!(strong.is_sorted());
        assert!(strong.iter().all(|added| *added <= most * 1.000_001));
        assert!(strong[4] > 0.999 * most);
    }

    #[test]
    fn test_scales_peak_at_the_detail_size() -> Result<(), Box<dyn Error>> {
        for size in 0..=3_u8 {
            let settings = SharpeningSettings {
                detail_size: size.into(),
                ..SharpeningSettings::default()
            };
            let strengths = Sharpening::new(1, settings)?.scales().map(|s| s.strength);
            assert_eq!(strengths[usize::from(size)], 1.75);
            let others = strengths.iter().filter(|strength| **strength < 1.75);
            assert_eq!(others.count(), 4);
        }
        Ok(())
    }

    #[test]
    fn test_reduced_step_leaves_out_what_is_too_fine_and_keeps_scales_apart() {
        let steps = |reduction| STEPS.map(|step| reduced_step(step, reduction));
        assert_eq!(steps(1.0), [1, 2, 4, 8, 16].map(Some));
        assert_eq!(steps(2.0), [None, Some(1), Some(2), Some(4), Some(8)]);
        assert_eq!(steps(2.5), [None, Some(1), Some(2), Some(3), Some(6)]);
        assert_eq!(steps(100.0), [None; 5]);
        for reduction in (100..3000).map(|hundredths| hundredths as f32 / 100.0) {
            let kept: Vec<usize> = steps(reduction).into_iter().flatten().collect();
            assert!(kept.windows(2).all(|pair| pair[0] < pair[1]), "{reduction}");
            assert!(kept.first().is_none_or(|step| *step > 0), "{reduction}");
        }
    }

    #[test]
    fn test_margin_is_as_far_as_the_edit_looks() -> Result<(), Box<dyn Error>> {
        assert_eq!(Sharpening::margin(1.0), 62);
        assert_eq!(Sharpening::margin(2.0), 30);
        assert_eq!(Sharpening::margin(100.0), 0);
        let sharpening = Sharpening::new(1, STRONG)?;
        for reduction in [1.0, 2.0, 2.5] {
            let margin = Sharpening::margin(reduction);
            // A dot strong enough to be seen as far as the smoothing of the coarsest scale reaches.
            let dot = image([2 * margin + 21, 1], |_, column| {
                [if column == margin + 10 { 1e9 } else { 0.0 }, 0.0, 0.0]
            })?;
            let changed = sharpening.apply(dot, reduction, &Workers::all())?;
            let changed = changed.pixels().iter().map(|pixel| pixel[0] != 0.0);
            let changed: Vec<bool> = changed.collect();
            let first = changed.iter().position(|changed| *changed);
            let last = changed.iter().rposition(|changed| *changed);
            assert_eq!((first, last), (Some(10), Some(2 * margin + 10)));
        }
        Ok(())
    }

    #[test]
    fn test_apply_to_a_reduced_image_matches_coarse_scales_and_leaves_out_fine_ones()
    -> Result<(), Box<dyn Error>> {
        // Only the scales after the finest, each with its pixels half as far apart.
        let wave = |row: usize, column: usize| {
            let lightness = 0.5 + 0.1 * (row as f32 / 5.0).sin() * (column as f32 / 7.0).cos();
            [lightness, 0.0, 0.0]
        };
        let full = image([128, 128], wave)?;
        let half = image([64, 64], |row, column| wave(2 * row, 2 * column))?;
        let settings = SharpeningSettings {
            detail_size: 2.0,
            noise_threshold: 0.0,
            ..SharpeningSettings::default()
        };
        let sharpening = Sharpening::new(1, settings)?;
        let sharp = sharpening.apply(full, 1.0, &Workers::all())?;
        let quick = sharpening.apply(half.clone(), 2.0, &Workers::all())?;
        let mut largest = 0.0_f32;
        for (at, (quick, before)) in quick.pixels().iter().zip(half.pixels()).enumerate() {
            let (row, column) = (at / 64, at % 64);
            let same = sharp.pixels()[2 * row * 128 + 2 * column];
            if (16..48).contains(&row) && (16..48).contains(&column) {
                assert!((quick[0] - same[0]).abs() < 0.003, "{quick:?}, {same:?}");
            }
            largest = largest.max((same[0] - before[0]).abs());
        }
        assert!(largest > 0.015, "{largest}");
        // An image too small for every scale stays as it is.
        let tiny = sharpening.apply(half.clone(), 100.0, &Workers::all())?;
        assert_eq!(tiny, half);
        Ok(())
    }

    #[test]
    fn test_apply_makes_an_edge_steeper() -> Result<(), Box<dyn Error>> {
        // Goes from dark to bright over a few pixels.
        let ramp = image([41, 5], |_, column| {
            let t = ((column as f32 - 17.0) / 6.0).clamp(0.0, 1.0);
            [0.4 + 0.2 * t, 0.0, 0.0]
        })?;
        let steepest = |image: &Image<Oklab>| {
            let row = &image.pixels()[2 * 41..3 * 41];
            row.windows(2)
                .map(|pair| pair[1][0] - pair[0][0])
                .fold(0.0, f32::max)
        };
        let before = steepest(&ramp);
        let settings = SharpeningSettings {
            noise_threshold: 0.0,
            ..SharpeningSettings::default()
        };
        let after = steepest(&sharpen(ramp, settings)?);
        assert!(after > 1.05 * before, "{after} after {before}");
        Ok(())
    }

    #[test]
    fn test_apply_keeps_hue_and_the_proportions_of_light() -> Result<(), Box<dyn Error>> {
        let before = image([40, 5], edge)?;
        let after = sharpen(before.clone(), SharpeningSettings::default())?;
        assert_ne!(after, before);
        for (after, before) in after.pixels().iter().zip(before.pixels()) {
            let factor = after[0] / before[0];
            let light = factor.powi(3);
            let (after, before) = (srgb_from_oklab(*after), srgb_from_oklab(*before));
            for (after, before) in after.iter().zip(before) {
                assert!((after - light * before).abs() < 1e-5);
            }
        }
        Ok(())
    }

    #[test]
    fn test_change_alters_lightness_alone_close_to_black() {
        for old in [-0.2, 0.0, 0.03] {
            assert_eq!(change([old, 0.1, -0.1], 0.5), [old + 0.5, 0.1, -0.1]);
        }
        let [lightness, a, b] = change([0.06, 0.1, -0.1], 0.06);
        assert!((lightness - 0.12).abs() < 1e-6);
        assert!((a - 0.15).abs() < 1e-5 && (b + 0.15).abs() < 1e-5);
        assert_eq!(change([0.5, 0.1, -0.1], 0.5), [1.0, 0.2, -0.2]);
        // Never the opposite hue.
        assert_eq!(change([0.5, 0.1, -0.1], -0.75), [-0.25, 0.0, 0.0]);
    }

    #[test]
    fn test_apply_keeps_every_value_finite() -> Result<(), Box<dyn Error>> {
        let values = [
            -2.0, -1e-9, 0.0, 1e-30, 1e-9, 0.029, 0.031, 0.5, 1.0, 40.0, 1e6,
        ];
        let original = image([50, 40], |row, column| {
            let value = values[(row * 5 + column * 3 + row * column) % values.len()];
            [value, 0.3, -0.3]
        })?;
        let sharpened = sharpen(original, STRONG)?;
        let mut numbers = sharpened.pixels().iter().flatten();
        assert!(numbers.all(|value| value.is_finite()));
        Ok(())
    }
}
