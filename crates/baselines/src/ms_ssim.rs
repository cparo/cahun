//! MS-SSIM, multi-scale structural similarity, from the published formulas (Wang, Simoncelli and Bovik,
//! "Multiscale structural similarity for image quality assessment", 2003).
//!
//! `docs/architecture/baselines.md` "How MS-SSIM is computed" fixes every detail. Changing one changes what
//! every difference threshold means.
//!
//! Patent condition (ADR-0103): this must not use wavelet, detail or edge layers. Each scale is only an image
//! half the size of the one before. It must give one number for the image, never a map of differences.

/// The weight of each scale, finest first.
///
/// Patent condition (ADR-0103): these are the published numbers. They must not come from screen size or
/// viewing distance, or be learned from people's judgments.
const SCALE_WEIGHTS: [f64; 5] = [0.0448, 0.2856, 0.3001, 0.2363, 0.1333];

/// The rows and columns of the window that statistics are taken in.
const WINDOW: usize = 11;

/// The standard deviation of the window's Gaussian weights, in pixels.
const SIGMA: f64 = 1.5;

/// The shortest side an image may have, so that the window still fits after halving it four times.
pub const SHORTEST_SIDE: usize = WINDOW << (SCALE_WEIGHTS.len() - 1);

/// One number for each pixel, row by row.
#[derive(Debug, Clone, PartialEq)]
pub struct Plane {
    width: usize,
    values: Vec<f64>,
}

impl Plane {
    /// A plane with these values, which must be whole rows of `width`, not zero.
    pub fn new(width: usize, values: Vec<f64>) -> Self {
        Self { width, values }
    }

    fn height(&self) -> usize {
        self.values.len() / self.width
    }

    /// The product of two planes of the same size, value by value.
    fn times(&self, other: &Self) -> Self {
        let pairs = self.values.iter().zip(&other.values);
        Self::new(self.width, pairs.map(|(a, b)| a * b).collect())
    }

    /// Half the size, by averaging blocks of 2 x 2. A leftover row or column is dropped.
    fn halved(&self) -> Self {
        let width = self.width / 2;
        let rows = self.values.chunks_exact(2 * self.width);
        let values = rows.flat_map(|rows| {
            let (upper, lower) = rows.split_at(self.width);
            let blocks = upper
                .as_chunks::<2>()
                .0
                .iter()
                .zip(lower.as_chunks::<2>().0);
            blocks.map(|(upper, lower)| (upper[0] + upper[1] + lower[0] + lower[1]) / 4.0)
        });
        Self::new(width, values.collect())
    }

    /// The weighted average in every window that fits inside the plane.
    fn averaged(&self, weights: &[f64; WINDOW]) -> Vec<f64> {
        let width = self.width - (WINDOW - 1);
        let mut across = vec![0.0; width * self.height()];
        let rows = self.values.chunks_exact(self.width);
        for (out, row) in across.chunks_exact_mut(width).zip(rows) {
            add_weighted(out, weights, |place| &row[place..]);
        }
        let mut averages = vec![0.0; width * (self.height() - (WINDOW - 1))];
        for (row, out) in averages.chunks_exact_mut(width).enumerate() {
            add_weighted(out, weights, |place| &across[(row + place) * width..]);
        }
        averages
    }
}

/// Adds to each value of `out` the values at its place in the 11 rows that `row` gives, each times its weight.
fn add_weighted<'a>(out: &mut [f64], weights: &[f64; WINDOW], row: impl Fn(usize) -> &'a [f64]) {
    for (place, weight) in weights.iter().enumerate() {
        for (out, value) in out.iter_mut().zip(row(place)) {
            *out += weight * value;
        }
    }
}

/// The window's weights along one side. Their sum is 1, and the window is their product for row and column.
fn window_weights() -> [f64; WINDOW] {
    let weights: [f64; WINDOW] = std::array::from_fn(|place| {
        let distance = place as f64 - (WINDOW / 2) as f64;
        (-distance * distance / (2.0 * SIGMA * SIGMA)).exp()
    });
    let sum: f64 = weights.iter().sum();
    weights.map(|weight| weight / sum)
}

/// The mean luminance score, and the mean contrast and structure score, over all windows of one scale.
fn scores(one: &Plane, other: &Plane, range: f64, weights: &[f64; WINDOW]) -> (f64, f64) {
    let c1 = (0.01 * range).powi(2);
    let c2 = (0.03 * range).powi(2);
    let [mean_one, mean_other] = [one, other].map(|plane| plane.averaged(weights));
    let square_one = one.times(one).averaged(weights);
    let square_other = other.times(other).averaged(weights);
    let product = one.times(other).averaged(weights);
    let (mut luminance, mut structure) = (0.0, 0.0);
    for (at, (x, y)) in mean_one.iter().zip(&mean_other).enumerate() {
        let (xx, yy, xy) = (x * x, y * y, x * y);
        let variances = (square_one[at] - xx) + (square_other[at] - yy);
        let covariance = product[at] - xy;
        luminance += (xy + xy + c1) / (xx + yy + c1);
        structure += (covariance + covariance + c2) / (variances + c2);
    }
    let count = mean_one.len() as f64;
    (luminance / count, structure / count)
}

/// How alike two planes of the same size are, for values with this dynamic range. 1 means identical.
///
/// It is not a number when the mean luminance score is negative, which needs values far outside normal ones.
/// `None` if a side is shorter than [`SHORTEST_SIDE`] or the sizes differ.
pub fn ms_ssim(one: &Plane, other: &Plane, range: f64) -> Option<f64> {
    let same_size = one.width == other.width && one.values.len() == other.values.len();
    if !same_size || one.width.min(one.height()) < SHORTEST_SIDE {
        return None;
    }
    let weights = window_weights();
    let (mut one, mut other) = (one.clone(), other.clone());
    let mut result = 1.0;
    for (scale, scale_weight) in SCALE_WEIGHTS.iter().enumerate() {
        if scale > 0 {
            (one, other) = (one.halved(), other.halved());
        }
        let (luminance, structure) = scores(&one, &other, range, &weights);
        // Only the scale's mean is limited. Single windows are not. Written so that it keeps NaN.
        let structure = if structure < 0.0 { 0.0 } else { structure };
        result *= structure.powf(*scale_weight);
        if scale == SCALE_WEIGHTS.len() - 1 {
            // A negative mean has no real power, which makes the result not a number.
            result *= luminance.powf(*scale_weight);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::scenes::random;

    /// A plane with this value at each row and column.
    fn plane(height: usize, width: usize, value: impl Fn(usize, usize) -> f64) -> Plane {
        let places = (0..height * width).map(|at| value(at / width, at % width));
        Plane::new(width, places.collect())
    }

    /// Checks the result for two planes, to within this distance.
    fn assert_near(
        (one, other): (&Plane, &Plane),
        range: f64,
        expected: f64,
        tolerance: f64,
    ) -> Result<(), Box<dyn Error>> {
        let found = ms_ssim(one, other, range).ok_or("too small")?;
        assert!(
            (found - expected).abs() <= tolerance,
            "{found}, not {expected}"
        );
        Ok(())
    }

    #[test]
    fn test_ms_ssim_matches_values_worked_out_independently() -> Result<(), Box<dyn Error>> {
        // The expected values come from a separate plain program, with whole 11 x 11 windows and deviations from
        // the mean. The sides are odd at several scales.
        let texture = plane(177, 183, |r, c| {
            ((3 * r * r + 7 * c + r * c) % 101) as f64 / 100.0
        });
        let changed = plane(177, 183, |r, c| {
            let change = ((5 * r + c * c) % 17) as f64 - 8.0;
            texture.values[r * 183 + c] + change / 40.0
        });
        assert_near((&texture, &changed), 1.0, 0.951_544_534_456_412_3, 1e-12)?;
        assert_near((&texture, &changed), 0.5, 0.946_448_957_258_369_1, 1e-12)?;
        // Smooth, partly below 0, and with other averages.
        let ramp = plane(177, 183, |r, c| (r + 2 * c) as f64 / 500.0 - 0.1);
        let changed = plane(177, 183, |r, c| {
            let squares = ((r / 8 + c / 8) % 2) as f64 / 50.0;
            0.8 * ramp.values[r * 183 + c] + 0.05 + squares
        });
        assert_near((&ramp, &changed), 1.0, 0.944_048_897_259_912_4, 1e-12)
    }

    #[test]
    fn test_ms_ssim_of_identical_planes_is_exactly_1() -> Result<(), Box<dyn Error>> {
        for scale in [1e-6, 1.0, 1e3] {
            let noise = plane(200, 190, |r, c| scale * (f64::from(random(r, c, 0)) - 0.3));
            assert_near((&noise, &noise), 1.0, 1.0, 0.0)?;
        }
        Ok(())
    }

    #[test]
    fn test_ms_ssim_raises_a_negative_mean_to_0() -> Result<(), Box<dyn Error>> {
        let texture = plane(176, 176, |r, c| f64::from(random(r, c, 0)));
        let inverted = plane(176, 176, |r, c| 1.0 - texture.values[r * 176 + c]);
        assert_near((&texture, &inverted), 1.0, 0.0, 0.0)?;
        // With only the finest scale reversed, one mean of 0 still gives 0, and not NaN.
        let stripes = |sign: f64| {
            plane(176, 176, move |r, c| {
                let fine = if (r + c) % 2 == 0 { 0.1 } else { -0.1 };
                0.5 + sign * fine + 0.3 * f64::from(random(r / 16, c / 16, 0))
            })
        };
        assert_near((&stripes(1.0), &stripes(-1.0)), 1.0, 0.0, 0.0)
    }

    #[test]
    fn test_ms_ssim_limits_the_mean_and_not_each_window() -> Result<(), Box<dyn Error>> {
        // A patch of 32 x 32 pixels with its texture inverted. ADR-0103 gives a difference of 0.063, and 0.055 if
        // each window's score were limited. Its texture was not kept. For this similar one, the separate program
        // gives 0.0627, and 0.0564 with each window limited.
        let texture = plane(176, 176, |r, c| {
            0.5 + 0.17 * (f64::from(random(r / 2, c / 2, 1)) - 0.5)
        });
        let patched = plane(176, 176, |r, c| {
            let value = texture.values[r * 176 + c];
            let inside = (72..104).contains(&r) && (72..104).contains(&c);
            if inside { 1.0 - value } else { value }
        });
        assert_near(
            (&texture, &patched),
            1.0,
            1.0 - 0.062_674_793_335_534_16,
            1e-12,
        )
    }

    #[test]
    fn test_ms_ssim_is_not_a_number_for_averages_of_opposite_signs() -> Result<(), Box<dyn Error>> {
        let [bright, negative] = [5.0, -5.0].map(|value| plane(176, 176, |_, _| value));
        assert!(
            ms_ssim(&bright, &negative, 1.0)
                .ok_or("too small")?
                .is_nan()
        );
        let broken = plane(176, 176, |r, _| if r == 90 { f64::NAN } else { 0.5 });
        assert!(ms_ssim(&broken, &broken, 1.0).ok_or("too small")?.is_nan());
        Ok(())
    }

    #[test]
    fn test_ms_ssim_rejects_small_or_unequal_planes() {
        let gray = |height, width| plane(height, width, |_, _| 0.5);
        assert_eq!(SHORTEST_SIDE, 176);
        for (one, other) in [
            ((175, 176), (175, 176)),
            ((176, 175), (176, 175)),
            ((176, 177), (177, 176)),
        ] {
            let (one, other) = (gray(one.0, one.1), gray(other.0, other.1));
            assert_eq!(ms_ssim(&one, &other, 1.0), None);
        }
    }

    #[test]
    fn test_halved_averages_blocks_and_drops_what_is_left_over() {
        let plane = plane(3, 5, |r, c| (10 * r + c) as f64);
        assert_eq!(plane.halved(), Plane::new(2, vec![5.5, 7.5]));
    }
}
