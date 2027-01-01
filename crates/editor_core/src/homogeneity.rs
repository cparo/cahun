//! Choosing between several versions of an image by how smooth each is along its direction.

use std::cmp::Ordering;
use std::ops::Range;

use crate::markesteijn::{Area, Colors, STRIDE};
use crate::x_trans::DIRECTIONS;

/// How far from a pixel its choice depends on the versions, in rows and columns.
pub const REACH: usize = 4;

/// A change up to this many times the smallest one counts as smooth. Changes are squared.
const TOLERANCE: f32 = 8.0;

/// The smoothness of every version at every pixel, with room to work it out.
pub struct Homogeneity {
    /// The pixels as lightness in CIELAB, and a* and b* with a part of the lightness mixed in.
    lab: Colors,
    /// For each version, how unevenly the color changes along its direction: the squared second
    /// difference, added up over those three numbers.
    change: Vec<Vec<f32>>,
    /// For each version, how many pixels of the 3x3 block around each one are smooth.
    smooth: Vec<Vec<u8>>,
    /// The smallest change in any version.
    smallest: Vec<f32>,
}

impl Homogeneity {
    /// Room for this many versions of `size` pixels.
    pub fn new(versions: usize, size: usize) -> Self {
        Self {
            lab: [(); 3].map(|()| vec![0.0; size]),
            change: vec![vec![0.0; size]; versions],
            smooth: vec![vec![0; size]; versions],
            smallest: vec![0.0; size],
        }
    }

    /// Notes how unevenly the color changes at each pixel of `area` along the direction of this version,
    /// where `step` is the distance to the next pixel on it.
    pub fn measure(
        &mut self,
        version: usize,
        colors: &Colors,
        to_xyz: &[[f32; 3]; 3],
        area: &Area,
        step: usize,
    ) {
        for row in area.grown(1).rows {
            let run = Area::run(row, &area.grown(1).columns);
            let [red, green, blue] = colors.each_ref().map(|plane| &plane[run.clone()]);
            let [l, a, b] = self.lab.each_mut().map(|plane| &mut plane[run.clone()]);
            for at in 0..run.len() {
                let pixel = [red[at], green[at], blue[at]];
                let [x, y, z] =
                    to_xyz.map(|m| root(m[0] * pixel[0] + m[1] * pixel[1] + m[2] * pixel[2]));
                // The published measure for L*, a* and b* is dL² + (da + 500/232 dL)² + (db - 500/580 dL)².
                // With these three numbers the same is a plain sum of squares.
                l[at] = 116.0 * y;
                a[at] = 500.0 * (x - 0.5 * y);
                b[at] = 200.0 * (0.5 * y - z);
            }
        }
        for row in area.rows.clone() {
            let run = Area::run(row, &area.columns);
            let change = &mut self.change[version][run.clone()];
            change.fill(0.0);
            for plane in &self.lab {
                let here = &plane[run.clone()];
                let before = &plane[run.start - step..run.end - step];
                let after = &plane[run.start + step..run.end + step];
                for at in 0..here.len() {
                    // Zero where the color changes evenly, as it does in smooth parts of a photo.
                    let bend = before[at] - 2.0 * here[at] + after[at];
                    change[at] += bend * bend;
                }
            }
        }
    }

    /// Counts the smooth pixels around each pixel of `area`, in every version. Elsewhere there are none.
    pub fn count(&mut self, area: &Area) {
        for smooth in &mut self.smooth {
            smooth.fill(0);
        }
        for row in area.rows.clone() {
            let run = Area::run(row, &area.columns);
            let smallest = &mut self.smallest[run.clone()];
            smallest.fill(f32::INFINITY);
            for change in &self.change {
                for (least, change) in smallest.iter_mut().zip(&change[run.clone()]) {
                    *least = least.min(*change);
                }
            }
            for (change, smooth) in self.change.iter().zip(&mut self.smooth) {
                let smooth = &mut smooth[run.clone()];
                for down in [0, STRIDE, 2 * STRIDE] {
                    for right in 0..3 {
                        let from = run.start + down + right - STRIDE - 1;
                        let near = &change[from..from + run.len()];
                        for at in 0..smooth.len() {
                            smooth[at] += u8::from(near[at] <= TOLERANCE * smallest[at]);
                        }
                    }
                }
            }
        }
    }

    /// For each version, adds up the counts of the 5x5 block around each pixel of one run. At most
    /// 25 x 9, so it always fits.
    pub fn sums(&self, run: Range<usize>, sums: &mut [Vec<u8>]) {
        for (smooth, sums) in self.smooth.iter().zip(sums) {
            sums.clear();
            sums.resize(run.len(), 0);
            for down in 0..5 {
                for right in 0..5 {
                    let from = run.start + down * STRIDE + right - 2 * STRIDE - 2;
                    for (sum, count) in sums.iter_mut().zip(&smooth[from..from + run.len()]) {
                        *sum += count;
                    }
                }
            }
        }
    }
}

/// Which versions to average at a pixel, given the sum of smooth pixels for each. With more than one pass,
/// those of the first come first, and then as many of the last, in the same order.
///
/// Of each direction's two versions, the one with the lower sum counts as having none. Then all those
/// are kept that are at most 1/8 below the highest, rounded down.
pub fn choose(sums: &mut [u8]) -> impl Fn(u8) -> bool + use<> {
    if sums.len() > DIRECTIONS {
        let (first, last) = sums.split_at_mut(DIRECTIONS);
        for (first, last) in first.iter_mut().zip(last) {
            match (*first).cmp(last) {
                Ordering::Less => *first = 0,
                Ordering::Greater => *last = 0,
                Ordering::Equal => {}
            }
        }
    }
    let most = sums.iter().fold(0, |most, sum| most.max(*sum));
    move |sum| sum >= most - most / 8
}

/// CIELAB's curve: close to the cube root of light, and a straight line near black and below.
fn root(light: f32) -> f32 {
    const KNEE: f32 = 0.008_856;
    const SLOPE: f32 = 7.787;
    // Written out, since the standard library's cube root would take as long as the rest of the algorithm.
    // Read as an integer, a float is close to its logarithm, so dividing that by 3 gives a guess. Each
    // round of Newton's method then about squares its error.
    let guess = f32::from_bits(light.to_bits() / 3 + 0x2a55_5555);
    let closer = (2.0 * guess + light / (guess * guess)) / 3.0;
    let cube_root = (2.0 * closer + light / (closer * closer)) / 3.0;
    if light > KNEE {
        cube_root
    } else {
        SLOPE * light + 16.0 / 116.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_root_is_close_to_cielabs_curve() {
        for light in (-100..=4000).map(|step| step as f32 / 200.0) {
            let expected = if light > 0.008_856 {
                light.cbrt()
            } else {
                7.787 * light + 16.0 / 116.0
            };
            let found = root(light);
            assert!(
                (found - expected).abs() < 3e-5 * expected.abs().max(1.0),
                "{light}: {found}"
            );
        }
    }

    /// Which versions are averaged, by their place.
    fn chosen(mut sums: Vec<u8>) -> Vec<usize> {
        let is_chosen = choose(&mut sums);
        let places = sums.iter().enumerate();
        places
            .filter(|(_, sum)| is_chosen(**sum))
            .map(|(place, _)| place)
            .collect()
    }

    #[test]
    fn test_choose_keeps_the_versions_close_to_the_best() {
        // 225 / 8 is 28 and a bit.
        assert_eq!(chosen(vec![225, 197, 196, 0]), [0, 1]);
        assert_eq!(chosen(vec![7, 6, 7, 5]), [0, 2]);
        assert_eq!(chosen(vec![8, 7, 6, 0]), [0, 1]);
        assert_eq!(chosen(vec![0; 4]), [0, 1, 2, 3]);
    }

    #[test]
    fn test_choose_drops_the_weaker_of_each_pair() {
        // Each close to the best, but weaker than the other version of its direction.
        assert_eq!(chosen(vec![100, 99, 90, 0, 99, 100, 90, 0]), [0, 2, 5, 6]);
    }

    #[test]
    fn test_measure_mixes_lightness_into_the_colors() {
        // Light whose cube roots are 0.5 everywhere but at one pixel.
        let mut colors = [(); 3].map(|()| vec![0.125; STRIDE * STRIDE]);
        let at = 10 * STRIDE + 10;
        for (plane, root) in colors.iter_mut().zip([0.6_f32, 0.7, 0.9]) {
            plane[at] = root.powi(3);
        }
        let same = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let area = Area {
            rows: 10..11,
            columns: 10..11,
        };
        let mut homogeneity = Homogeneity::new(1, STRIDE * STRIDE);
        homogeneity.measure(0, &colors, &same, &area, 1);
        // Second differences of L*, a* and b*.
        let (l, a, b) = (2.0 * 116.0 * 0.2, 2.0 * 500.0 * -0.1, 2.0 * 200.0 * -0.2);
        let (a, b): (f32, f32) = (a + 500.0 / 232.0 * l, b - 500.0 / 580.0 * l);
        let expected = l * l + a * a + b * b;
        assert!((homogeneity.change[0][at] / expected - 1.0).abs() < 1e-3);
    }

    #[test]
    fn test_count_finds_the_version_that_changes_least() {
        let area = Area {
            rows: 10..30,
            columns: 10..30,
        };
        // Stripes along the rows: no change to the right, and much of it downward.
        let plane: Vec<f32> = (0..STRIDE * STRIDE)
            .map(|at| if at / STRIDE % 2 == 0 { 0.2 } else { 0.7 })
            .collect();
        let colors = [plane.clone(), plane.clone(), plane];
        let gray = [[0.0, 1.0, 0.0]; 3];
        let mut homogeneity = Homogeneity::new(2, STRIDE * STRIDE);
        homogeneity.measure(0, &colors, &gray, &area, 1);
        homogeneity.measure(1, &colors, &gray, &area, STRIDE);
        homogeneity.count(&area.shrunk(1));
        let mut sums = vec![Vec::new(); 2];
        homogeneity.sums(Area::run(20, &(20..21)), &mut sums);
        assert_eq!(sums, [vec![225], vec![0]]);
    }
}
