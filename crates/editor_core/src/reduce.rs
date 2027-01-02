//! Making an image smaller, to show it in a window.

use std::ops::Range;

use crate::error::Abandoned;
use crate::image::{ColorSpace, Image, Linear};
use crate::part::Part;
use crate::sensor::Turn;
use crate::workers::Workers;

/// The pixels that an image is reduced to, laid out so that its frame becomes a whole number of them. They go on
/// beyond the frame, as far as the image has whole ones, so that edits can read what lies there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Grid {
    /// The width and height of the image.
    image: (usize, usize),
    /// The frame, in pixels of the image.
    frame: Part,
    /// The width and height that the frame is reduced to.
    size: (usize, usize),
}

/// Which pixels an image in the edit chain has: a part of a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pixels {
    pub(crate) grid: Grid,
    pub(crate) part: Part,
}

impl Grid {
    /// The pixels of an image of this width and height themselves.
    pub(crate) fn full(image: (usize, usize)) -> Self {
        Self::new(image, Part::whole(image), image)
    }

    /// The pixels for an image of this width and height whose frame is reduced to `size`. Each side of that becomes at
    /// least 1, and at most what the frame has.
    pub(crate) fn new(image: (usize, usize), frame: Part, size: (usize, usize)) -> Self {
        let size = (size.0.clamp(1, frame.width), size.1.clamp(1, frame.height));
        Self { image, frame, size }
    }

    /// The width and height that the frame is reduced to.
    pub(crate) fn size(&self) -> (usize, usize) {
        self.size
    }

    /// The width and height of everything, in reduced pixels.
    pub(crate) fn whole(&self) -> (usize, usize) {
        (self.columns().reduced(), self.rows().reduced())
    }

    /// Where the frame lies in that.
    pub(crate) fn framed(&self) -> Part {
        Part {
            left: self.columns().before(),
            top: self.rows().before(),
            width: self.size.0,
            height: self.size.1,
        }
    }

    /// Whether its pixels are those of the image itself.
    pub(crate) fn is_full_size(&self) -> bool {
        self.size == self.frame.size()
    }

    /// How many of the image's pixels one reduced pixel is wide and high.
    pub(crate) fn reduction(&self) -> f32 {
        let pixels = (self.frame.width * self.frame.height) as f64;
        (pixels / (self.size.0 * self.size.1) as f64).sqrt() as f32
    }

    /// The grid that gives the same pixels for the image before it was turned by this much, and where this part of them
    /// was then.
    pub(crate) fn before_turn(&self, turn: Turn, part: &Part) -> (Self, Part) {
        let (image, frame) = self.frame.before_turn(turn, self.image);
        let (size, _) = Part::whole(self.size).before_turn(turn, self.size);
        let (_, part) = part.before_turn(turn, self.whole());
        (Self { image, frame, size }, part)
    }

    /// Where the reduced pixels lie across the image and down it.
    pub(crate) fn axes(&self) -> [Axis; 2] {
        [self.columns().axis(), self.rows().axis()]
    }

    fn columns(&self) -> Line {
        Line {
            image: self.image.0,
            start: self.frame.left,
            length: self.frame.width,
            to: self.size.0,
        }
    }

    fn rows(&self) -> Line {
        Line {
            image: self.image.1,
            start: self.frame.top,
            length: self.frame.height,
            to: self.size.1,
        }
    }
}

/// A row or column of an image and how it is reduced.
#[derive(Debug, Clone, Copy)]
struct Line {
    /// How many pixels the image has along it.
    image: usize,
    /// How many of them lie before the frame.
    start: usize,
    /// How many lie in the frame.
    length: usize,
    /// How many reduced pixels those become.
    to: usize,
}

impl Line {
    /// How many whole reduced pixels there are before the frame.
    fn before(&self) -> usize {
        self.start * self.to / self.length
    }

    /// How many whole reduced pixels there are altogether.
    fn reduced(&self) -> usize {
        let after = self.image - self.start - self.length;
        self.before() + self.to + after * self.to / self.length
    }

    /// Where the first reduced pixel starts, in units of 1/`to` of a pixel. All of them start at a whole number then.
    fn origin(&self) -> usize {
        self.start * self.to - self.before() * self.length
    }

    fn axis(&self) -> Axis {
        let to = self.to as f64;
        Axis {
            start: self.origin() as f64 / to,
            step: self.length as f64 / to,
        }
    }
}

/// Where the reduced pixels of a row or column lie in the image. At the image's own size, `start` is exactly 0 and `step`
/// exactly 1.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Axis {
    /// Where the first one starts, in pixels of the image.
    start: f64,
    /// How many of those each is wide.
    pub(crate) step: f64,
}

impl Axis {
    /// The middle of this reduced pixel, in pixels of the image from its edge.
    pub(crate) fn middle(&self, at: usize) -> f64 {
        self.start + (at as f64 + 0.5) * self.step
    }

    /// Which reduced pixel has its middle at this place. What is between two gives a fraction.
    pub(crate) fn at(&self, place: f64) -> f64 {
        (place - self.start) / self.step - 0.5
    }
}

/// The width and height of the largest image with the shape of `image` that fits in `room`, both as width and
/// height. It is never larger than `image`, and at least one pixel wide and high.
pub fn fitted_size(image: (usize, usize), room: (usize, usize)) -> (usize, usize) {
    let share = |room: usize, side: usize| room as f64 / side as f64;
    let scale = share(room.0, image.0).min(share(room.1, image.1)).min(1.0);
    let side = |side: usize, room: usize| {
        let scaled = (side as f64 * scale).round() as usize;
        scaled.min(room).max(1)
    };
    (side(image.0, room.0), side(image.1, room.1))
}

/// The image reduced to this width and height, each at least 1 and at most the image's own. The whole image
/// stays visible, so a different shape stretches it.
///
/// Light is mixed with the Catmull-Rom kernel, widened to cover every pixel that is combined. Next to strong
/// edges, values can go a little beyond those of the image. At the image's own size, nothing changes.
///
/// # Errors
///
/// When the work was abandoned.
pub fn reduce<S: Linear>(
    image: &Image<S>,
    width: usize,
    height: usize,
    workers: &Workers,
) -> Result<Image<S>, Abandoned> {
    let whole = Part::whole((image.width(), image.height()));
    let grid = Grid::new((whole.width, whole.height), whole, (width, height));
    reduce_as(image, |pixel| pixel, &grid, &grid.framed(), workers)
}

/// This frame of the image, which must lie in it, reduced to this width and height by averaging. Each is at least 1 and
/// at most the frame's own. Each pixel gets the mean of the light in its place. Pixels that lie in the place of several count for each by their share.
/// `to_linear` first brings the image into a color space whose light can be mixed.
pub(crate) fn average_as<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    frame: &Part,
    size: (usize, usize),
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    let grid = Grid::new((image.width(), image.height()), *frame, size);
    let framed = grid.framed();
    mix(image, to_linear, &grid, &framed, Mix::average, workers)
}

/// This part of the image on this grid, which is for images of its size. The pixels are exactly those that all of it would
/// have there, and the rest is not calculated. If the frame is the whole image, they are also those of [`reduce`]. `to_linear` first brings the image into a color space whose light can be mixed, a row at a time.
pub(crate) fn reduce_as<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    grid: &Grid,
    part: &Part,
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    mix(image, to_linear, grid, part, Mix::new, workers)
}

/// This part of the image reduced with the mixes that `mix_for` gives, as [`Mix::new`] does.
fn mix<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    grid: &Grid,
    part: &Part,
    mix_for: fn(usize, &Line) -> Mix,
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    let whole = Part::whole(grid.whole());
    let part = part.overlap(&whole).unwrap_or(whole);
    let (columns, rows) = (grid.columns(), grid.rows());
    let columns: Vec<Mix> = (part.left..part.right())
        .map(|at| mix_for(at, &columns))
        .collect();
    let rows: Vec<Mix> = (part.top..part.bottom())
        .map(|at| mix_for(at, &rows))
        .collect();
    // Only these rows and columns of the image count.
    let (used_rows, used_columns) = (used(&rows), used(&columns));
    let mut narrowed = vec![[0.0; 3]; part.width * used_rows.len()];
    workers.share_rows(&mut narrowed, part.width, |first, rows| {
        let whole =
            image.pixels()[(used_rows.start + first) * image.width()..].chunks_exact(image.width());
        let mut row = vec![[0.0; 3]; used_columns.len()];
        for (sums, whole) in rows.chunks_exact_mut(part.width).zip(whole) {
            for (linear, pixel) in row.iter_mut().zip(&whole[used_columns.start..]) {
                *linear = to_linear(*pixel);
            }
            for (sum, mix) in sums.iter_mut().zip(&columns) {
                let pixels = &row[mix.first - used_columns.start..];
                for (pixel, weight) in pixels.iter().zip(&mix.weights) {
                    add(sum, pixel, *weight);
                }
            }
        }
    })?;
    let mut pixels = vec![[0.0; 3]; part.width * part.height];
    workers.share_rows(&mut pixels, part.width, |first, sums| {
        for (sums, mix) in sums.chunks_exact_mut(part.width).zip(&rows[first..]) {
            let first = mix.first - used_rows.start;
            let rows = narrowed[first * part.width..].chunks_exact(part.width);
            for (row, weight) in rows.zip(&mix.weights) {
                for (sum, pixel) in sums.iter_mut().zip(row) {
                    add(sum, pixel, *weight);
                }
            }
        }
    })?;
    Ok(Image::from_complete_rows(part.width, pixels))
}

/// The pixels of a line that these mixes, which are in order, take anything from.
fn used(mixes: &[Mix]) -> Range<usize> {
    let start = mixes.first().map_or(0, |mix| mix.first);
    let end = mixes.last().map_or(0, |mix| mix.first + mix.weights.len());
    start..end
}

/// Adds this share of a pixel to a sum.
fn add(sum: &mut [f32; 3], pixel: &[f32; 3], weight: f32) {
    for (sum, value) in sum.iter_mut().zip(pixel) {
        *sum += value * weight;
    }
}

/// Which of a line's pixels make up one pixel of the reduced line.
struct Mix {
    /// The place of the first.
    first: usize,
    /// How much of each, from the first on. Their sum is 1.
    weights: Vec<f32>,
}

impl Mix {
    /// The mix for the reduced pixel `at` of this line.
    fn new(at: usize, line: &Line) -> Self {
        let scale = line.length as f64 / line.to as f64;
        let origin = line.origin() as f64 / line.to as f64;
        // Pixels are squares, so the middle of the first is at 0.5.
        let middle = (at as f64 + 0.5) * scale - 0.5 + origin;
        let first = (middle - 2.0 * scale).ceil().max(0.0) as usize;
        let last = ((middle + 2.0 * scale).floor() as usize).min(line.image - 1);
        let weights = (first..=last)
            .map(|pixel| catmull_rom((pixel as f64 - middle) / scale))
            .collect();
        Self::weighted(first, weights)
    }

    /// The same by averaging.
    fn average(at: usize, line: &Line) -> Self {
        // In units of 1/to of a pixel, every edge is a whole number.
        let (to, origin) = (line.to, line.origin());
        let (start, end) = (origin + at * line.length, origin + (at + 1) * line.length);
        let first = start / to;
        let last = (end - 1) / to;
        let covered = |pixel: usize| ((pixel + 1) * to).min(end) - (pixel * to).max(start);
        Self::weighted(first, (first..=last).map(|at| covered(at) as f64).collect())
    }

    /// Pixels from `first` on that count in these proportions.
    fn weighted(first: usize, weights: Vec<f64>) -> Self {
        let sum: f64 = weights.iter().sum();
        Self {
            first,
            weights: weights.iter().map(|weight| (weight / sum) as f32).collect(),
        }
    }
}

/// The Catmull-Rom kernel: how much a pixel counts at this distance.
pub(crate) fn catmull_rom(distance: f64) -> f64 {
    let x = distance.abs();
    if x < 1.0 {
        (1.5 * x - 2.5) * x * x + 1.0
    } else if x < 2.0 {
        ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::image::LinearSrgb;

    #[test]
    fn test_fitted_size_keeps_the_shape_and_never_enlarges() {
        for (image, room, expected) in [
            ((6000, 4000), (3000, 3000), (3000, 2000)),
            ((4000, 6000), (3000, 3000), (2000, 3000)),
            ((6000, 4000), (2999, 5000), (2999, 1999)),
            ((60, 40), (3000, 3000), (60, 40)),
            ((60, 40), (60, 40), (60, 40)),
            ((6000, 1), (100, 100), (100, 1)),
            ((60, 40), (0, 0), (1, 1)),
        ] {
            assert_eq!(fitted_size(image, room), expected, "{image:?} in {room:?}");
        }
    }

    #[test]
    fn test_reduce_to_the_same_size_changes_nothing() -> Result<(), Box<dyn Error>> {
        let pixels = (0..35).map(|at| [at as f32, 0.5, -1.0]).collect();
        let image = Image::<LinearSrgb>::new(7, pixels).ok_or("no image")?;
        assert_eq!(reduce(&image, 7, 5, &Workers::all())?, image);
        Ok(())
    }

    #[test]
    fn test_reduce_keeps_an_even_color_and_its_size_up_to_the_edges() -> Result<(), Box<dyn Error>>
    {
        let image =
            Image::<LinearSrgb>::new(31, vec![[0.25, 0.5, 1.0]; 31 * 23]).ok_or("no image")?;
        for (width, height) in [(30, 22), (10, 7), (3, 23), (1, 1)] {
            let reduced = reduce(&image, width, height, &Workers::all())?;
            assert_eq!((reduced.width(), reduced.height()), (width, height));
            for pixel in reduced.pixels() {
                for (value, expected) in pixel.iter().zip([0.25, 0.5, 1.0]) {
                    assert!((value - expected).abs() < 1e-5, "{width} x {height}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_average_as_gives_the_mean_of_each_place() -> Result<(), Box<dyn Error>> {
        let line = |values: &[f32]| values.iter().map(|value| [*value; 3]).collect();
        let whole = Image::<LinearSrgb>::new(5, line(&[1.0, 2.0, 3.0, 4.0, 9.0])).ok_or("none")?;
        let average = |width| -> Result<Image<LinearSrgb>, Abandoned> {
            let frame = Part::whole((5, 1));
            average_as(&whole, |pixel| pixel, &frame, (width, 1), &Workers::all())
        };
        assert_eq!(average(5)?, whole);
        // The third pixel lies half in each place.
        let expected = [(1.0 + 2.0 + 1.5) / 2.5, (1.5 + 4.0 + 9.0) / 2.5];
        for (pixel, expected) in average(2)?.pixels().iter().zip(expected) {
            assert!((pixel[0] - expected).abs() < 1e-5, "{pixel:?}");
        }
        let turned = Image::<LinearSrgb>::new(1, whole.pixels().to_vec()).ok_or("none")?;
        let average = |frame| -> Result<Image<LinearSrgb>, Abandoned> {
            average_as(&turned, |pixel| pixel, &frame, (1, 1), &Workers::all())
        };
        let mean = average(Part::whole((1, 5)))?.pixels()[0][0];
        assert!((mean - 19.0 / 5.0).abs() < 1e-5);
        // Only what lies in the frame counts.
        let frame = Part {
            left: 0,
            top: 1,
            width: 1,
            height: 2,
        };
        assert_eq!(average(frame)?.pixels(), [[2.5; 3]]);
        Ok(())
    }

    #[test]
    fn test_reduce_as_of_a_part_equals_that_part_of_the_whole() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let pixels = (0..83 * 57)
            .map(|at| [(at * 7919 % 1009) as f32 / 1009.0, at as f32, 0.1])
            .collect();
        let image = Image::<LinearSrgb>::new(83, pixels).ok_or("no image")?;
        for size in [(83, 57), (42, 29), (41, 28), (17, 50), (1, 1)] {
            let whole = reduce(&image, size.0, size.1, &workers)?;
            let grid = Grid::new((83, 57), Part::whole((83, 57)), size);
            let (right, bottom) = (size.0 - 1, size.1 - 1);
            let middle = (right / 2, bottom / 2);
            // Each corner, each border and the middle.
            for left in [0, middle.0, right] {
                for top in [0, middle.1, bottom] {
                    let one = Part::whole((1, 1));
                    let part = Part { left, top, ..one }.widened(5, size);
                    let found: Image<LinearSrgb> =
                        reduce_as(&image, |pixel| pixel, &grid, &part, &workers)?;
                    assert_eq!(found, whole.part(&part, &workers)?, "{size:?}, {part:?}");
                }
            }
        }
        Ok(())
    }

    /// A frame that no size below reduces to whole pixels on every side.
    const FRAME: Part = Part {
        left: 13,
        top: 5,
        width: 50,
        height: 41,
    };

    #[test]
    fn test_grid_reaches_beyond_the_frame_as_far_as_the_image() {
        let image = (83, 57);
        for (size, whole, corner) in [
            ((50, 41), image, (13, 5)),
            ((25, 20), (6 + 25 + 10, 2 + 20 + 5), (6, 2)),
            ((1, 1), (1, 1), (0, 0)),
            ((999, 0), (83, 1), (13, 0)),
        ] {
            let grid = Grid::new(image, FRAME, size);
            let framed = grid.framed();
            assert_eq!(grid.whole(), whole, "{size:?}");
            assert_eq!((framed.left, framed.top), corner, "{size:?}");
            assert_eq!((framed.width, framed.height), grid.size());
        }
        assert!(Grid::new(image, FRAME, (50, 41)).is_full_size());
        assert_eq!(
            Grid::new(image, FRAME, (25, 41)).reduction(),
            2.0_f32.sqrt()
        );
    }

    #[test]
    fn test_reduce_as_puts_the_frame_on_whole_pixels() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        // Light that rises evenly to the right and down, so that each mix away from the borders is the light in its middle.
        let pixels = (0..83 * 57).map(|at| [(at % 83) as f32, (at / 83) as f32, 0.0]);
        let image = Image::<LinearSrgb>::new(83, pixels.collect()).ok_or("no image")?;
        for size in [(50, 41), (25, 20), (17, 13)] {
            let grid = Grid::new((83, 57), FRAME, size);
            let all = Part::whole(grid.whole());
            let all: Image<LinearSrgb> = reduce_as(&image, |pixel| pixel, &grid, &all, &workers)?;
            let framed = all.part(&grid.framed(), &workers)?;
            let scale = (50.0 / size.0 as f32, 41.0 / size.1 as f32);
            for (at, [across, down, _]) in framed.pixels().iter().enumerate() {
                let (column, row) = ((at % size.0) as f32, (at / size.0) as f32);
                let middle = (
                    13.0 + (column + 0.5) * scale.0 - 0.5,
                    5.0 + (row + 0.5) * scale.1 - 0.5,
                );
                assert!((across - middle.0).abs() < 0.02, "{size:?}, {at}: {across}");
                // The frame is close enough to the top and bottom for the mix to end there.
                let is_inside = row > 1.0 && row < size.1 as f32 - 2.0;
                assert!(
                    !is_inside || (down - middle.1).abs() < 0.02,
                    "{size:?}, {at}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn test_before_turn_gives_the_same_pixels() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let pixels = (0..83 * 57).map(|at| [(at * 7919 % 1009) as f32 / 1009.0; 3]);
        let lying = Image::<LinearSrgb>::new(83, pixels.collect()).ok_or("no image")?;
        for turn in [
            Turn::None,
            Turn::Half,
            Turn::Clockwise,
            Turn::Counterclockwise,
        ] {
            let upright = lying.clone().turned(turn, &workers)?;
            let size = (upright.width(), upright.height());
            let frame = Part {
                left: 11,
                top: 7,
                width: 37,
                height: 29,
            };
            let grid = Grid::new(size, frame, (17, 15));
            let part = grid.framed().widened(3, grid.whole());
            let (before, part_before) = grid.before_turn(turn, &part);
            let found: Image<LinearSrgb> =
                reduce_as(&lying, |pixel| pixel, &before, &part_before, &workers)?;
            let found = found.turned(turn, &workers)?;
            let expected: Image<LinearSrgb> =
                reduce_as(&upright, |pixel| pixel, &grid, &part, &workers)?;
            assert_eq!(found.width(), expected.width(), "{turn:?}");
            for (found, expected) in found.pixels().iter().zip(expected.pixels()) {
                assert!((found[0] - expected[0]).abs() < 1e-5, "{turn:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_reduce_mixes_light_and_keeps_places() -> Result<(), Box<dyn Error>> {
        // Black and white squares of one pixel in the left half, and black in the right.
        let pixels = (0..64 * 64)
            .map(|at| {
                [if at % 64 < 32 && (at / 64 + at) % 2 == 0 {
                    1.0
                } else {
                    0.0
                }; 3]
            })
            .collect();
        let image = Image::<LinearSrgb>::new(64, pixels).ok_or("no image")?;
        let reduced = reduce(&image, 16, 16, &Workers::all())?;
        for row in reduced.pixels().as_chunks::<16>().0 {
            // Half of the light, which is not the middle of sRGB's encoded values.
            assert!((row[4][0] - 0.5).abs() < 0.01, "{:?}", row[4]);
            assert!(row[12][0].abs() < 0.01, "{:?}", row[12]);
        }
        Ok(())
    }
}
