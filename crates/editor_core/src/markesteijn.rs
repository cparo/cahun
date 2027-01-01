//! Frank Markesteijn's algorithm for demosaicing X-Trans sensors, written from the description in
//! `docs/research/x-trans-demosaicing-patents.md`.
//!
//! Every missing color is estimated along each of four directions, which gives four versions of the
//! image. More passes then refine them. At each pixel, the versions in which the colors around it change
//! least along their own direction are averaged.
//!
//! The image is made in blocks, each from the sensor values up to `MARGIN` pixels around it. The result
//! does not depend on how the image is divided.

use std::ops::Range;

use crate::demosaic::{Average, Mosaic};
use crate::homogeneity::{self, Homogeneity};
use crate::sensor::TILE;
use crate::x_trans::{self, DIRECTIONS, Mix, RED, STEPS, Site};

/// How many passes estimate the colors. Those after the first work out green again.
const PASSES: usize = 3;

/// How many versions are compared: those of the first pass, and those of the last.
const VERSIONS: usize = if PASSES > 1 {
    2 * DIRECTIONS
} else {
    DIRECTIONS
};

/// How far the red and blue pixels can be that a green one in a 2x2 block takes its colors from.
const BLOCK_REACH: usize = 2;

/// How much further out a pass needs green than it gives finished colors.
const GREEN_REACH: usize = BLOCK_REACH + x_trans::REACH;

/// How much further out a pass needs the finished colors of the one before than it gives its own. Green
/// is worked out again from pixels up to 2 away.
const PASS_REACH: usize = GREEN_REACH + 2;

/// How far from a pixel the sensor values can be that its color depends on, in rows and columns.
const MARGIN: usize = reach_of_pass(0) + GREEN_REACH + x_trans::REACH;

/// The most rows and columns in a block.
const BLOCK: usize = 192;

/// How far apart the rows of a block are stored.
pub const STRIDE: usize = BLOCK + 2 * MARGIN;

/// How far around a block this pass must give finished colors, for what comes after it.
const fn reach_of_pass(pass: usize) -> usize {
    homogeneity::REACH + (PASSES - 1 - pass) * PASS_REACH
}

/// Red, green and blue of a block's pixels, each row by row.
pub type Colors = [Vec<f32>; 3];

/// A rectangle of pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Area {
    /// Its rows.
    pub rows: Range<usize>,
    /// Its columns.
    pub columns: Range<usize>,
}

impl Area {
    /// The area with this many more pixels on each side, as far as positions go.
    pub fn grown(&self, by: usize) -> Self {
        let grow = |range: &Range<usize>| range.start.saturating_sub(by)..range.end + by;
        Self {
            rows: grow(&self.rows),
            columns: grow(&self.columns),
        }
    }

    /// The part of it that is also in `other`.
    fn within(&self, other: &Self) -> Self {
        let both = |a: &Range<usize>, b: &Range<usize>| {
            let start = a.start.max(b.start);
            start..a.end.min(b.end).max(start)
        };
        Self {
            rows: both(&self.rows, &other.rows),
            columns: both(&self.columns, &other.columns),
        }
    }

    /// The area without this many pixels on each side.
    pub fn shrunk(&self, by: usize) -> Self {
        let shrink = |range: &Range<usize>| {
            let start = range.start + by;
            start..range.end.saturating_sub(by).max(start)
        };
        Self {
            rows: shrink(&self.rows),
            columns: shrink(&self.columns),
        }
    }

    /// The area as positions in a block that starts at this row and column.
    fn seen_from(&self, (top, left): (usize, usize)) -> Self {
        Self {
            rows: self.rows.start - top..self.rows.end - top,
            columns: self.columns.start - left..self.columns.end - left,
        }
    }

    /// Where a block stores these columns of one of its rows.
    pub fn run(row: usize, columns: &Range<usize>) -> Range<usize> {
        row * STRIDE + columns.start..row * STRIDE + columns.end
    }
}

/// Finds the missing colors of an X-Trans image. `None` if the sensor has another layout.
///
/// Close to the edges, pixels that lack some of those to mix get an average instead. `to_xyz` turns white-balanced camera colors into CIE XYZ where white is (1, 1, 1). No value is limited,
/// other than each estimate of green to the range of the greens around it. The color a pixel recorded is
/// kept as it is.
pub fn markesteijn(mosaic: &Mosaic<'_>, to_xyz: &[[f32; 3]; 3]) -> Option<Vec<[f32; 3]>> {
    let (height, width) = (mosaic.crop.height, mosaic.crop.width);
    let mut pixels = vec![[0.0; 3]; height * width];
    let mut block = Block::new(mosaic, to_xyz)?;
    for top in (0..height).step_by(BLOCK) {
        for left in (0..width).step_by(BLOCK) {
            let area = Area {
                rows: top..height.min(top + BLOCK),
                columns: left..width.min(left + BLOCK),
            };
            block.demosaic(&area, |row, column, colors| {
                let start = row * width + column;
                pixels[start..start + colors.len()].copy_from_slice(colors);
            });
        }
    }
    Some(pixels)
}

/// One block after another, with everything needed to demosaic it.
struct Block<'a> {
    mosaic: &'a Mosaic<'a>,
    to_xyz: &'a [[f32; 3]; 3],
    average: Average,
    /// What to mix at each place of the sensor's tile.
    sites: Vec<Site>,
    /// The row and column of the crop where the block starts.
    origin: (usize, usize),
    /// The sensor values.
    values: Vec<f32>,
    /// The results of the first pass for each direction, then those of the last.
    versions: Vec<Colors>,
    homogeneity: Homogeneity,
}

/// Every [`TILE`]th pixel of a row.
type Positions = std::iter::StepBy<Range<usize>>;

impl<'a> Block<'a> {
    /// Room for a block. `None` if the sensor does not have the X-Trans layout.
    fn new(mosaic: &'a Mosaic<'a>, to_xyz: &'a [[f32; 3]; 3]) -> Option<Self> {
        let size = STRIDE * STRIDE;
        let colors = || [(); 3].map(|()| vec![0.0; size]);
        Some(Self {
            mosaic,
            to_xyz,
            average: Average::new(mosaic.layout),
            sites: x_trans::sites(mosaic.layout, STRIDE)?,
            origin: (0, 0),
            values: vec![0.0; size],
            versions: (0..VERSIONS).map(|_| colors()).collect(),
            homogeneity: Homogeneity::new(VERSIONS, size),
        })
    }

    /// Demosaics `area`, which has at most [`BLOCK`] rows and columns. Passes on each of its rows, with the
    /// row and column where it starts.
    fn demosaic(&mut self, area: &Area, finish: impl FnMut(usize, usize, &[[f32; 3]])) {
        let image = Area {
            rows: 0..self.mosaic.crop.height,
            columns: 0..self.mosaic.crop.width,
        };
        // These pixels have all those to mix around them. The others are the border.
        let inner = image.shrunk(x_trans::REACH);
        self.load(&area.grown(MARGIN).within(&image), &inner);
        let origin = self.origin;
        // The area with this much around it, where `limit` has it.
        let around = |by, limit: &Area| area.grown(by).within(limit).seen_from(origin);

        for (direction, (down, right)) in STEPS.into_iter().enumerate() {
            let step = (down * STRIDE as isize + right).unsigned_abs();
            for pass in 0..PASSES {
                let first = pass == 0;
                let version = if first {
                    direction
                } else {
                    direction + DIRECTIONS
                };
                if pass == 1 {
                    let (from, to) = self.versions.split_at_mut(DIRECTIONS);
                    for (from, to) in from[direction].iter().zip(&mut to[direction]) {
                        to.copy_from_slice(from);
                    }
                }
                let reach = reach_of_pass(pass);
                self.estimate_green(
                    version,
                    direction,
                    first,
                    &around(reach + GREEN_REACH, &inner),
                );
                self.estimate_others(version, direction, &around(reach + BLOCK_REACH, &inner));
                self.estimate_in_blocks(version, direction, &around(reach, &inner));
                if first || pass == PASSES - 1 {
                    // A change is measured between neighbors, so one pixel further in.
                    let area = around(homogeneity::REACH - 1, &image.shrunk(1));
                    let colors = &self.versions[version];
                    self.homogeneity
                        .measure(version, colors, self.to_xyz, &area, step);
                }
            }
        }
        self.homogeneity
            .count(&around(homogeneity::REACH - 2, &image.shrunk(2)));
        self.average_smoothest(area, &inner, finish);
    }

    /// Starts a block with the sensor values of `window`. Pixels outside `inner` get averaged colors, in
    /// every version.
    fn load(&mut self, window: &Area, inner: &Area) {
        self.origin = (window.rows.start, window.columns.start);
        for row in window.rows.clone() {
            let start = row * self.mosaic.crop.width;
            let values = &self.mosaic.values[start..][window.columns.clone()];
            let to = (row - window.rows.start) * STRIDE;
            self.values[to..to + values.len()].copy_from_slice(values);
            for (at, column) in (to..).zip(window.columns.clone()) {
                let inside = inner.rows.contains(&row) && inner.columns.contains(&column);
                if inside {
                    let own = self.mosaic.color(row, column);
                    for version in &mut self.versions[..DIRECTIONS] {
                        version[own][at] = self.values[at];
                    }
                } else {
                    let pixel = self.average.at(self.mosaic, row, column);
                    for version in &mut self.versions[..DIRECTIONS] {
                        for (plane, value) in version.iter_mut().zip(pixel) {
                            plane[at] = value;
                        }
                    }
                }
            }
        }
    }

    /// What to mix in each row of `area`, and at which of its pixels.
    fn each_site(&self, area: &Area) -> impl Iterator<Item = (&Site, Positions)> {
        let top = self.mosaic.crop.top + self.origin.0;
        let left = self.mosaic.crop.left + self.origin.1 + area.columns.start;
        let columns = area.columns.clone();
        area.rows.clone().flat_map(move |row| {
            let run = Area::run(row, &columns);
            (0..TILE.min(run.len())).map(move |skip| {
                let place = (top + row) % TILE * TILE + (left + skip) % TILE;
                let positions = (run.start + skip..run.end).step_by(TILE);
                (&self.sites[place], positions)
            })
        })
    }

    /// Estimates green at the red and blue pixels of `area`: from the sensor values in the first pass, and
    /// from the colors of the pass before in later ones.
    fn estimate_green(&mut self, version: usize, direction: usize, first: bool, area: &Area) {
        let mut colors = std::mem::take(&mut self.versions[version]);
        let [red, green, blue] = &mut colors;
        for (site, positions) in self.each_site(area) {
            let Site::Colored(site) = site else {
                continue;
            };
            let own = if site.own == RED { &*red } else { &*blue };
            for at in positions {
                let estimate = if first {
                    let parts = site.green[direction];
                    let parts =
                        parts.map(|(distance, weight)| weight * self.values[near(at, distance)]);
                    parts.iter().sum()
                } else {
                    self.values[at] + mix_differences(green, own, at, &site.refined[direction])
                };
                let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
                for distance in site.around {
                    let value = self.values[near(at, distance)];
                    low = low.min(value);
                    high = high.max(value);
                }
                green[at] = estimate.max(low).min(high);
            }
        }
        self.versions[version] = colors;
    }

    /// Estimates red at the blue pixels of `area`, blue at the red ones, and both at the lone greens.
    fn estimate_others(&mut self, version: usize, direction: usize, area: &Area) {
        let mut colors = std::mem::take(&mut self.versions[version]);
        let [red, green, blue] = &mut colors;
        let fill = |plane: &mut [f32], positions: Positions, mix: &Mix<2>| {
            for at in positions {
                plane[at] = green[at] + mix_differences(&self.values, green, at, mix);
            }
        };
        for (site, positions) in self.each_site(area) {
            match site {
                Site::Colored(site) => {
                    let plane = if site.other == RED {
                        &mut *red
                    } else {
                        &mut *blue
                    };
                    fill(plane, positions, &site.others[direction]);
                }
                Site::Lone(mixes) => {
                    let [for_red, for_blue] = &mixes[direction];
                    fill(red, positions.clone(), for_red);
                    fill(blue, positions, for_blue);
                }
                Site::Block(_) => {}
            }
        }
        self.versions[version] = colors;
    }

    /// Estimates red and blue at the green pixels of `area` that are in 2x2 blocks.
    fn estimate_in_blocks(&mut self, version: usize, direction: usize, area: &Area) {
        let mut colors = std::mem::take(&mut self.versions[version]);
        let [red, green, blue] = &mut colors;
        for (site, positions) in self.each_site(area) {
            let Site::Block(mixes) = site else {
                continue;
            };
            for at in positions {
                for plane in [&mut *red, &mut *blue] {
                    plane[at] = green[at] + mix_differences(plane, green, at, &mixes[direction]);
                }
            }
        }
        self.versions[version] = colors;
    }

    /// Averages the versions that are smoothest around each pixel of `area`. Pixels outside `inner` have
    /// the same color in all of them.
    fn average_smoothest(
        &self,
        area: &Area,
        inner: &Area,
        mut finish: impl FnMut(usize, usize, &[[f32; 3]]),
    ) {
        let mut sums = vec![Vec::new(); VERSIONS];
        let mut finished = Vec::with_capacity(BLOCK);
        let inside = area.within(inner);
        for row in area.rows.clone() {
            let run = Area::run(row - self.origin.0, &area.seen_from(self.origin).columns);
            finished.clear();
            finished.extend(run.map(|at| self.versions[0].each_ref().map(|plane| plane[at])));
            if inside.rows.contains(&row) && !inside.columns.is_empty() {
                let run = Area::run(row - self.origin.0, &inside.seen_from(self.origin).columns);
                self.homogeneity.sums(run.clone(), &mut sums);
                for (place, (at, column)) in run.zip(inside.columns.clone()).enumerate() {
                    let most = sums.iter().fold(0, |most, sums| sums[place].max(most));
                    let (mut total, mut count) = ([0.0; 3], 0.0);
                    for (sums, colors) in sums.iter().zip(&self.versions) {
                        if homogeneity::is_close(sums[place], most) {
                            for (total, plane) in total.iter_mut().zip(colors) {
                                *total += plane[at];
                            }
                            count += 1.0;
                        }
                    }
                    let mut pixel = total.map(|total| total / count);
                    pixel[self.mosaic.color(row, column)] = self.values[at];
                    finished[column - area.columns.start] = pixel;
                }
            }
            finish(row, area.columns.start, &finished);
        }
    }
}

/// The position this far away.
fn near(at: usize, distance: isize) -> usize {
    at.wrapping_add_signed(distance)
}

/// The weighted sum of how much `a` is above `b` at the pixels of a mix.
fn mix_differences(a: &[f32], b: &[f32], at: usize, mix: &Mix<2>) -> f32 {
    let [first, second] = mix.map(|(distance, weight)| {
        let near = near(at, distance);
        weight * (a[near] - b[near])
    });
    first + second
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::sensor::tests::x_trans;
    use crate::sensor::{Crop, FilterLayout};

    /// Camera colors that are already close to XYZ.
    const TO_XYZ: [[f32; 3]; 3] = [[0.5, 0.3, 0.2], [0.2, 0.7, 0.1], [0.0, 0.1, 0.9]];

    /// Where the last pass and the choice between versions have only mixed colors to work with, and none
    /// of the averaged ones at the border.
    const AWAY_FROM_BORDER: usize = MARGIN + x_trans::REACH;

    /// A crop of this size that starts at this row and column of the sensor.
    fn crop(top: usize, left: usize, width: usize, height: usize) -> Crop {
        Crop {
            top,
            left,
            width,
            height,
        }
    }

    /// The values a sensor records of an image with these colors.
    fn record(
        crop: Crop,
        layout: &FilterLayout,
        color: impl Fn(usize, usize) -> [f32; 3],
    ) -> Vec<f32> {
        (0..crop.width * crop.height)
            .map(|at| {
                let (row, column) = (at / crop.width, at % crop.width);
                color(row, column)[layout.color(crop.top + row, crop.left + column) as usize]
            })
            .collect()
    }

    /// Numbers from -0.5 to 1.5 in no order.
    fn noise(count: usize) -> Vec<f32> {
        let mut state = 1_u32;
        let next = |_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as f32 / 32768.0 - 0.5
        };
        (0..count).map(next).collect()
    }

    /// The largest difference between two colors.
    fn difference(a: [f32; 3], b: [f32; 3]) -> f32 {
        a.iter()
            .zip(b)
            .fold(0.0, |most, (a, b)| (a - b).abs().max(most))
    }

    #[test]
    fn test_markesteijn_keeps_flat_colors_wherever_the_crop_starts() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let flat = [0.25, 0.5, 2.0];
        for start in 0..TILE * TILE {
            let crop = crop(start / TILE, start % TILE, 17, 14);
            let values = record(crop, &layout, |_, _| flat);
            let mosaic = Mosaic {
                values: &values,
                crop,
                layout: &layout,
            };
            let pixels = markesteijn(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
            assert_eq!(pixels.len(), values.len());
            for pixel in pixels {
                assert!(difference(pixel, flat) < 1e-5, "{start}: {pixel:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_markesteijn_works_on_the_smallest_crops() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        for (width, height) in [(3, 3), (3, 40), (40, 3), (6, 6), (7, 7), (8, 9)] {
            let crop = crop(1, 2, width, height);
            let values = record(crop, &layout, |_, _| [0.5; 3]);
            let mosaic = Mosaic {
                values: &values,
                crop,
                layout: &layout,
            };
            let pixels = markesteijn(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
            assert!(
                pixels
                    .iter()
                    .all(|pixel| difference(*pixel, [0.5; 3]) < 1e-5)
            );
        }
        Ok(())
    }

    #[test]
    fn test_markesteijn_keeps_recorded_values_and_stays_finite() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let crop = crop(2, 5, 70, 60);
        for scale in [1.0, 1000.0] {
            let values: Vec<f32> = noise(70 * 60).iter().map(|value| value * scale).collect();
            let mosaic = Mosaic {
                values: &values,
                crop,
                layout: &layout,
            };
            let pixels = markesteijn(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
            for (at, pixel) in pixels.iter().enumerate() {
                assert_eq!(pixel[mosaic.color(at / 70, at % 70)], values[at]);
                assert!(pixel.iter().all(|value| value.is_finite()));
            }
            assert_eq!(markesteijn(&mosaic, &TO_XYZ), Some(pixels));
        }
        Ok(())
    }

    /// The worst and the mean difference from the truth near an edge between two colors, for this algorithm
    /// and then for averaging. `past` says how far a pixel is past the edge.
    fn errors_at_edge(
        past: impl Fn(isize, isize) -> isize,
        sides: [[f32; 3]; 2],
    ) -> Result<[(f32, f32); 2], Box<dyn Error>> {
        const SIZE: usize = 2 * AWAY_FROM_BORDER + 14;
        let layout = x_trans()?;
        let middle = SIZE as isize / 2;
        let truth = |row: usize, column: usize| {
            sides[usize::from(past(row as isize - middle, column as isize - middle) >= 0)]
        };
        let crop = crop(0, 0, SIZE, SIZE);
        let values = record(crop, &layout, truth);
        let mosaic = Mosaic {
            values: &values,
            crop,
            layout: &layout,
        };
        let sharp = markesteijn(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
        let soft = Average::new(&layout).all(&mosaic);
        Ok([sharp, soft].map(|pixels| {
            let inside = AWAY_FROM_BORDER..SIZE - AWAY_FROM_BORDER;
            let (mut worst, mut sum) = (0.0_f32, 0.0);
            for row in inside.clone() {
                for column in inside.clone() {
                    let error = difference(pixels[row * SIZE + column], truth(row, column));
                    worst = worst.max(error);
                    sum += error;
                }
            }
            (worst, sum / (inside.len() * inside.len()) as f32)
        }))
    }

    #[test]
    fn test_markesteijn_gives_sharp_edges_without_a_zipper() -> Result<(), Box<dyn Error>> {
        let edges: [fn(isize, isize) -> isize; 4] = [
            |down, _| down,
            |_, right| right,
            |down, right| right - down,
            |down, right| right + down,
        ];
        let gray = [[0.1; 3], [0.8; 3]];
        let colored = [[0.5, 0.2, 0.1], [0.3, 0.6, 0.7]];
        for (direction, past) in edges.into_iter().enumerate() {
            // At every place in the pattern.
            for start in 0..TILE as isize {
                let past = |down, right| past(down, right) - start;
                // Every pixel is right, so none stands out along the edge.
                let [sharp, soft] = errors_at_edge(past, gray)?;
                assert!(
                    sharp.0 < 1e-5 && soft.0 > 0.3,
                    "{direction}, {start}: {sharp:?}"
                );
                let [sharp, soft] = errors_at_edge(past, colored)?;
                if direction < 2 {
                    assert!(
                        sharp.0 < 1e-5 && soft.0 > 0.3,
                        "{direction}, {start}: {sharp:?}"
                    );
                } else {
                    // A diagonal of green pixels has no red or blue of its own to go by.
                    assert!(
                        sharp.1 < 0.6 * soft.1,
                        "{direction}, {start}: {sharp:?} {soft:?}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_markesteijn_does_not_depend_on_the_blocks() -> Result<(), Box<dyn Error>> {
        const WIDTH: usize = BLOCK + 9;
        const HEIGHT: usize = 2 * MARGIN + 20;
        let layout = x_trans()?;
        let values = noise(WIDTH * HEIGHT);
        let mosaic = Mosaic {
            values: &values,
            crop: crop(3, 1, WIDTH, HEIGHT),
            layout: &layout,
        };
        let whole = markesteijn(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
        let mut block = Block::new(&mosaic, &TO_XYZ).ok_or("not X-Trans")?;
        for (rows, columns) in [
            (0..1, 0..1),
            (30..41, BLOCK - 20..BLOCK + 9),
            (HEIGHT - 8..HEIGHT, 1..4),
            (35..36, 90..91),
            (2..HEIGHT, 50..61),
        ] {
            let area = Area { rows, columns };
            let mut count = 0;
            block.demosaic(&area, |row, column, pixels| {
                let start = row * WIDTH + column;
                assert_eq!(pixels, &whole[start..start + pixels.len()], "{area:?}");
                count += pixels.len();
            });
            assert_eq!(count, area.rows.len() * area.columns.len());
        }
        Ok(())
    }

    #[test]
    fn test_markesteijn_refuses_other_layouts() -> Result<(), Box<dyn Error>> {
        use crate::sensor::FilterColor::{Blue, Green, Red};
        let layout = FilterLayout::new(std::array::from_fn(|row| {
            std::array::from_fn(|column| [Red, Green, Blue][(row + column) % 3])
        }))?;
        let mosaic = Mosaic {
            values: &[0.5; 81],
            crop: crop(0, 0, 9, 9),
            layout: &layout,
        };
        assert_eq!(markesteijn(&mosaic, &TO_XYZ), None);
        Ok(())
    }
}
