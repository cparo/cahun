//! The hot pixel fix: finding pixels that read far too bright whatever the light, and replacing them.

use std::ops::Range;

use crate::demosaic::Mosaic;
use crate::error::{Abandoned, EditError};
use crate::noise::Noise;
use crate::workers::Workers;

/// How far from a pixel its color is looked at, in rows and columns.
const REACH: usize = 2;

/// The rows and columns of the window around a pixel.
const WINDOW: usize = 2 * REACH + 1;

/// The places around a pixel within its window.
const AROUND: usize = WINDOW * WINDOW - 1;

/// How many pixels are worked on at once, so that the processor can do the same to several.
const LANES: usize = 64;

/// The color of places outside the image, which no pixel has.
const OUTSIDE: u32 = 3;

/// A hot pixel is brighter than this many times the brightest pixel of its color nearby.
const TIMES_BRIGHTEST: f32 = 1.5;

/// How many times the noise it must be above that as well.
const TIMES_NOISE: f32 = 6.0;

/// A pixel is part of a detail if one of another color beside it rises by more than this share of its own
/// rise.
const DETAIL_SHARE: f32 = 0.15;

/// The hot pixel fix of the sensor stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotPixelFix {
    version: u32,
    enabled: bool,
}

impl HotPixelFix {
    /// The versions of this step, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// The hot pixel fix of this version, on or off.
    ///
    /// # Errors
    ///
    /// When there is no such version.
    pub fn new(version: u32, enabled: bool) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        Ok(Self { version, enabled })
    }

    /// Which version of the step this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Whether hot pixels are replaced. If not, the step changes nothing.
    pub fn enabled(&self) -> bool {
        self.enabled
    }
}

/// The newest version, turned on.
impl Default for HotPixelFix {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
        }
    }
}

/// A hot pixel, and what to do about it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Replacement {
    /// The place of the pixel among the values.
    pub at: usize,
    /// Its new value.
    pub value: f32,
}

/// Finds the hot pixels of sensor values, which must have the black level subtracted and be in the units that
/// `noise` was measured in. They are given in order, and every one is judged by these values alone.
///
/// A pixel without others of its color within reach is never hot.
pub fn find_hot_pixels(
    mosaic: &Mosaic<'_>,
    noise: &Noise,
    workers: &Workers,
) -> Result<Vec<Replacement>, Abandoned> {
    let (height, width) = (mosaic.crop.height, mosaic.crop.width);
    let framed = Framed::new(mosaic, workers)?;
    let medians = framed.medians(workers)?;
    let mut rises = vec![0.0; medians.len()];
    workers.share_runs(&mut rises, |first, run| {
        let pairs = framed.values[first..].iter().zip(&medians[first..]);
        for (to, pair) in run.iter_mut().zip(pairs) {
            *to = rise(pair);
        }
    })?;
    let hot_in_row = |row: usize| -> Vec<Replacement> {
        let places = (0..width).map(|column| (row, column));
        places
            .filter_map(|(row, column)| {
                let at = framed.at(row, column);
                // Patent condition (ADR-0102): the check that protects detail comes first. A pixel that fails it
                // is never tested for being hot.
                if framed.is_detail(&rises, at) {
                    return None;
                }
                let brightest = framed.brightest(at)?;
                // Patent condition (ADR-0101, ADR-0102): the noise is that expected at the brightest neighbor,
                // never at the pixel being tested. It does not come from ISO or gain.
                let margin = TIMES_NOISE * noise.variance(brightest).sqrt();
                // Patent condition (ADR-0102): only bright pixels are looked for. There is no test for dark ones.
                let hot = framed.values[at] > TIMES_BRIGHTEST * brightest.max(0.0) + margin;
                // Patent condition (ADR-0102): the new value is the median of the others, without the hot pixel
                // itself, and never comes from a gradient.
                hot.then(|| Replacement {
                    at: row * width + column,
                    value: medians[at],
                })
            })
            .collect()
    };
    Ok(workers.collect(height, hot_in_row)?.concat())
}

/// How far a value is above the median around it. 0 if there is none.
fn rise((value, median): (&f32, &f32)) -> f32 {
    if median.is_nan() { 0.0 } else { value - median }
}

/// The values with a frame around them that is as wide as a window reaches, so that every pixel has a whole
/// window.
struct Framed {
    values: Vec<f32>,
    /// The color of each place, or [`OUTSIDE`].
    colors: Vec<u32>,
    /// The places in a row, with the frame.
    stride: usize,
}

impl Framed {
    fn new(mosaic: &Mosaic<'_>, workers: &Workers) -> Result<Self, Abandoned> {
        let (height, width) = (mosaic.crop.height, mosaic.crop.width);
        let stride = width + 2 * REACH;
        let size = stride * (height + 2 * REACH);
        let mut framed = Self {
            values: vec![0.0; size],
            colors: vec![OUTSIDE; size],
            stride,
        };
        let image = framed.image_rows();
        workers.share_rows(&mut framed.values[image.clone()], stride, |first, rows| {
            let from = mosaic.values[first * width..].chunks_exact(width);
            for (to, from) in rows.chunks_exact_mut(stride).zip(from) {
                to[REACH..][..width].copy_from_slice(from);
            }
        })?;
        workers.share_rows(&mut framed.colors[image], stride, |first, rows| {
            for (row, colors) in (first..).zip(rows.chunks_exact_mut(stride)) {
                for (column, color) in colors[REACH..][..width].iter_mut().enumerate() {
                    *color = mosaic.color(row, column) as u32;
                }
            }
        })?;
        Ok(framed)
    }

    /// The places in the rows of the image, with the frame at their sides.
    fn image_rows(&self) -> Range<usize> {
        REACH * self.stride..self.values.len() - REACH * self.stride
    }

    /// Where the pixel in this row and column of the image is.
    fn at(&self, row: usize, column: usize) -> usize {
        (row + REACH) * self.stride + column + REACH
    }

    /// The places around this one within reach. Which of them have its color is for the caller to test.
    fn around(&self, at: usize) -> impl Iterator<Item = usize> {
        // Patent condition (ADR-0102): one window serves all colors, and each place in it is tested for its
        // color. There is no stored pattern of places for each color.
        let corner = at - REACH * self.stride - REACH;
        let window = (0..WINDOW * WINDOW).map(move |place| (place / WINDOW, place % WINDOW));
        window
            .filter(|place| *place != (REACH, REACH))
            .map(move |(row, column)| corner + row * self.stride + column)
    }

    /// The highest value around a pixel of its own color, if there is one.
    fn brightest(&self, at: usize) -> Option<f32> {
        let others = self
            .around(at)
            .filter(|near| self.colors[*near] == self.colors[at]);
        others.map(|near| self.values[near]).reduce(f32::max)
    }

    /// Whether a pixel seems to be part of a detail, as one of another color that touches its side also rises.
    fn is_detail(&self, rises: &[f32], at: usize) -> bool {
        let limit = DETAIL_SHARE * rises[at];
        let sides = [at - self.stride, at - 1, at + 1, at + self.stride];
        // Patent condition (ADR-0102): only pixels of another color are looked at.
        let others = sides
            .into_iter()
            .filter(|near| self.colors[*near] != self.colors[at] && self.colors[*near] != OUTSIDE);
        others.into_iter().any(|near| rises[near] > limit)
    }

    /// For each place, the median of the others of its own color within reach. Not a number if there are none,
    /// as in the frame.
    fn medians(&self, workers: &Workers) -> Result<Vec<f32>, Abandoned> {
        let mut medians = vec![f32::NAN; self.values.len()];
        let exchanges = exchanges(AROUND);
        let image = &mut medians[self.image_rows()];
        workers.share_rows(image, self.stride, |first, rows| {
            for (row, medians) in (first..).zip(rows.chunks_exact_mut(self.stride)) {
                let inside = &mut medians[REACH..self.stride - REACH];
                for (chunk, medians) in inside.chunks_mut(LANES).enumerate() {
                    self.median_of_each(self.at(row, chunk * LANES), &exchanges, medians);
                }
            }
        })?;
        Ok(medians)
    }

    /// Puts the median around each pixel, starting with the one at `first`, in `medians`.
    fn median_of_each(&self, first: usize, exchanges: &[(usize, usize)], medians: &mut [f32]) {
        let count = medians.len();
        let own = &self.colors[first..first + count];
        // Other colors are replaced by infinity and minus infinity in turn, which leaves the middle alone.
        let mut filler = [f32::INFINITY; LANES];
        let mut sorted = [[0.0; LANES]; AROUND];
        for (near, to) in self.around(first).zip(&mut sorted) {
            let near = near..near + count;
            let values = self.values[near.clone()].iter().zip(&self.colors[near]);
            let lanes = to.iter_mut().zip(&mut filler).zip(own).zip(values);
            for (((to, filler), own), (value, color)) in lanes {
                let same = color == own;
                *to = if same { *value } else { *filler };
                *filler = if same { *filler } else { -*filler };
            }
        }
        for (low, high) in exchanges {
            let (start, end) = sorted.split_at_mut(*high);
            for (low, high) in start[*low].iter_mut().zip(&mut end[0]) {
                let (a, b) = (*low, *high);
                *low = a.min(b);
                *high = a.max(b);
            }
        }
        let middle = sorted[AROUND / 2 - 1].iter().zip(&sorted[AROUND / 2]);
        for ((median, (lower, upper)), filler) in medians.iter_mut().zip(middle).zip(&filler) {
            // An odd number of fillers has one more infinity, and then the lower one is the middle.
            let odd = *filler < 0.0;
            *median = if odd { *lower } else { (lower + upper) / 2.0 };
        }
    }
}

/// Which places to compare, and exchange if the first is higher, to sort this many values. It is Batcher's
/// odd-even merge sort, whose steps are the same whatever the values are.
fn exchanges(count: usize) -> Vec<(usize, usize)> {
    let halvings = |from: usize| std::iter::successors(Some(from), |n| (*n > 1).then_some(n / 2));
    let doublings = std::iter::successors(Some(1), |n| Some(n * 2)).take_while(|n| *n < count);
    let mut exchanges = Vec::new();
    for run in doublings {
        for apart in halvings(run) {
            for start in (apart % run..count - apart).step_by(2 * apart) {
                for low in start..(start + apart).min(count - apart) {
                    if low / (2 * run) == (low + apart) / (2 * run) {
                        exchanges.push((low, low + apart));
                    }
                }
            }
        }
    }
    exchanges
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::noise::tests::{known, normal, record};
    use crate::sensor::tests::x_trans;
    use crate::sensor::{Crop, FilterLayout, TILE};

    /// The variance for each signal, and without light.
    const NOISE: [f32; 2] = [2.0, 50.0];

    /// Wider than what is worked on at once, and starting away from the corner of a tile.
    const CROP: Crop = Crop {
        top: 3,
        left: 1,
        width: 71,
        height: 20,
    };

    /// A noisy image of CROP's size where each color has one signal.
    fn flat(layout: &FilterLayout) -> Vec<f32> {
        record(CROP, layout, NOISE, |_, _, color| {
            [300.0, 1000.0, 500.0][color]
        })
    }

    fn find(
        values: &[f32],
        crop: Crop,
        layout: &FilterLayout,
    ) -> Result<Vec<Replacement>, Abandoned> {
        let mosaic = Mosaic {
            values,
            crop,
            layout,
        };
        find_hot_pixels(&mosaic, &known(NOISE), &Workers::all())
    }

    /// The color of a place among the values of a crop.
    fn color(at: usize, crop: Crop, layout: &FilterLayout) -> usize {
        layout.color(crop.top + at / crop.width, crop.left + at % crop.width) as usize
    }

    /// The other values of a pixel's color within 2 pixels, in order.
    fn others(values: &[f32], crop: Crop, layout: &FilterLayout, at: usize) -> Vec<f32> {
        let near = |near: &usize| {
            let rows = (near / crop.width).abs_diff(at / crop.width);
            let columns = (near % crop.width).abs_diff(at % crop.width);
            *near != at && rows <= 2 && columns <= 2
        };
        let of_color = |near: &usize| color(*near, crop, layout) == color(at, crop, layout);
        let near = (0..values.len()).filter(near).filter(of_color);
        let mut others: Vec<f32> = near.map(|near| values[near]).collect();
        others.sort_by(f32::total_cmp);
        others
    }

    fn median(sorted: &[f32]) -> Option<f32> {
        let count = sorted.len();
        (count > 0).then(|| (sorted[(count - 1) / 2] + sorted[count / 2]) / 2.0)
    }

    /// The step as it is defined, one pixel after another.
    fn defined(values: &[f32], crop: Crop, layout: &FilterLayout) -> Vec<Replacement> {
        let others = |at| others(values, crop, layout, at);
        let rise = |at: usize| median(&others(at)).map_or(0.0, |median| values[at] - median);
        let noise = |signal: f32| (NOISE[0] * signal.max(0.0) + NOISE[1]).sqrt();
        let pixels = (0..values.len()).filter_map(|at| {
            let beside = (0..values.len()).filter(|near| {
                let rows = (near / crop.width).abs_diff(at / crop.width);
                let columns = (near % crop.width).abs_diff(at % crop.width);
                rows + columns == 1 && color(*near, crop, layout) != color(at, crop, layout)
            });
            if beside.into_iter().any(|near| rise(near) > 0.15 * rise(at)) {
                return None;
            }
            let others = others(at);
            let brightest = *others.last()?;
            let limit = 1.5 * brightest.max(0.0) + 6.0 * noise(brightest);
            let value = median(&others)?;
            (values[at] > limit).then_some(Replacement { at, value })
        });
        pixels.collect()
    }

    /// The place `down` and `right` of the middle of CROP's image, where every window is whole.
    fn middle(down: usize, right: usize) -> usize {
        (8 + down) * CROP.width + 30 + right
    }

    /// A place in the middle that matches.
    fn place(matches: impl Fn(usize) -> bool) -> Result<usize, &'static str> {
        let mut places = (0..TILE * TILE).map(|at| middle(at / TILE, at % TILE));
        places.find(|at| matches(*at)).ok_or("no such place")
    }

    #[test]
    fn test_new_checks_the_version() -> Result<(), Box<dyn Error>> {
        let off = HotPixelFix::new(1, false)?;
        assert_eq!((off.version(), off.enabled()), (1, false));
        let result = HotPixelFix::new(2, true);
        assert_eq!(result, Err(EditError::UnknownVersion(2)));
        Ok(())
    }

    #[test]
    fn test_default_is_the_newest_version_and_on() {
        let default = HotPixelFix::default();
        assert_eq!(HotPixelFix::VERSIONS.last(), Some(&default.version()));
        assert!(default.enabled());
    }

    #[test]
    fn test_find_hot_pixels_replaces_a_single_one_by_the_median() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let clean = flat(&layout);
        assert_eq!(find(&clean, CROP, &layout)?, []);
        // Every place of a tile, and so every color.
        for at in (0..TILE * TILE).map(|at| middle(at / TILE, at % TILE)) {
            let mut values = clean.clone();
            values[at] = 9000.0;
            let others = others(&clean, CROP, &layout, at);
            let value = median(&others).ok_or("no others")?;
            assert_eq!(find(&values, CROP, &layout)?, [Replacement { at, value }]);
        }
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_handles_edges_and_corners() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let clean = flat(&layout);
        let (height, width) = (CROP.height, CROP.width);
        for at in 0..clean.len() {
            let (row, column) = (at / width, at % width);
            if row.min(height - 1 - row) < 2 || column.min(width - 1 - column) < 2 {
                let mut values = clean.clone();
                values[at] = 9000.0;
                let others = others(&clean, CROP, &layout, at);
                let expected = median(&others).map(|value| Replacement { at, value });
                assert_eq!(find(&values, CROP, &layout)?.first().copied(), expected);
                assert!(expected.is_some(), "{row}, {column}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_keeps_detail_that_touches_other_colors() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let clean = flat(&layout);
        let color = |at| color(at, CROP, &layout);
        for at in (0..TILE * TILE).map(|at| middle(at / TILE, at % TILE)) {
            // A speck of light, strongest in the middle.
            let mut values = clean.clone();
            values[at] += 8000.0;
            let sides = [at - 1, at + 1, at - CROP.width, at + CROP.width];
            for near in sides {
                values[near] += 2000.0;
            }
            assert_eq!(find(&values, CROP, &layout)?, []);
            // One raised pixel of another color is enough, if it is raised enough.
            for near in sides.into_iter().filter(|near| color(*near) != color(at)) {
                for (share, found) in [(0.10, 1), (0.20, 0)] {
                    let mut values = clean.clone();
                    values[at] += 8000.0;
                    values[near] += share * 8000.0;
                    let hot = find(&values, CROP, &layout)?;
                    let hot = hot.iter().filter(|hot| hot.at == at).count();
                    assert_eq!(hot, found, "{share} beside {at}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_does_not_take_its_own_color_for_detail() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let mut values = flat(&layout);
        let green = |at| color(at, CROP, &layout) == 1;
        let at = place(|at| green(at) && green(at + 1))?;
        values[at] = 9000.0;
        values[at + 1] = 3000.0;
        let found = find(&values, CROP, &layout)?;
        assert_eq!(found.iter().map(|hot| hot.at).collect::<Vec<_>>(), [at]);
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_judges_by_the_values_before_it() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let clean = flat(&layout);
        let color = |at| color(at, CROP, &layout);
        // Two reds within reach of each other, which do not touch.
        let at = place(|at| color(at) == 0 && color(at + 2) == 0)?;
        for (hottest, other) in [(at, at + 2), (at + 2, at)] {
            let mut values = clean.clone();
            values[hottest] = 9000.0;
            values[other] = 4000.0;
            // The other one would be found too if the hottest were replaced before.
            let value = median(&others(&values, CROP, &layout, hottest)).ok_or("no others")?;
            let expected = Replacement { at: hottest, value };
            assert_eq!(find(&values, CROP, &layout)?, [expected]);
            values[hottest] = value;
            assert_eq!(find(&values, CROP, &layout)?.len(), 1);
        }
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_compares_with_the_noise_at_the_brightest_neighbor()
    -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        for (signal, brightest) in [(1000.0, 1200.0), (0.0, 0.0), (-20.0, -20.0)] {
            let mut values = vec![signal; CROP.width * CROP.height];
            let at = place(|at| {
                let color = |at| color(at, CROP, &layout);
                color(at) == 0 && color(at + 2) == 0
            })?;
            values[at + 2] = brightest;
            let noise = (2.0 * f32::max(brightest, 0.0) + 50.0).sqrt();
            let limit = 1.5 * f32::max(brightest, 0.0) + 6.0 * noise;
            for (value, count) in [(limit - 1.0, 0), (limit + 1.0, 1)] {
                values[at] = value;
                assert_eq!(find(&values, CROP, &layout)?.len(), count, "{value}");
            }
            // Nothing looks for dark pixels.
            values[at] = -9000.0;
            assert_eq!(find(&values, CROP, &layout)?, []);
        }
        Ok(())
    }

    #[test]
    fn test_find_hot_pixels_follows_the_definition_for_every_size_and_start()
    -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let mut count = 0;
        for (at, (width, height)) in [(3, 3), (4, 9), (12, 5), (67, 8), (23, 14)]
            .into_iter()
            .enumerate()
        {
            let crop = Crop {
                top: at,
                left: 5 - at,
                width,
                height,
            };
            // Values around 0, with many specks.
            let mut values = record(crop, &layout, NOISE, |_, column, _| column as f32);
            for (value, speck) in values
                .iter_mut()
                .zip(normal(width * height + 99)[99..].iter())
            {
                *value += if *speck > 1.2 { 400.0 * speck } else { 0.0 };
            }
            let found = find(&values, crop, &layout)?;
            count += found.len();
            assert_eq!(found, defined(&values, crop, &layout), "{width} x {height}");
        }
        assert!(count > 10, "{count}");
        Ok(())
    }

    #[test]
    fn test_exchanges_sort_any_number_of_values() {
        for count in 0..=AROUND {
            let mut values = normal(count);
            for (low, high) in exchanges(count) {
                assert!(low < high);
                if values[high] < values[low] {
                    values.swap(low, high);
                }
            }
            assert!(values.is_sorted(), "{count}");
        }
    }
}
