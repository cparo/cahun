//! Turning an image by any angle, and where each part of the photo then lies.
//!
//! The turned image is the smallest rectangle of whole pixels that the turned photo fits in, and both have their middle in
//! the same place. Its corners lie outside the photo. There, an edit reads the photo mirrored at its outermost pixels, as sharpening
//! does at the borders of a photo that is not turned. No frame ever reaches there.
//!
//! Only the part of it that is needed is calculated. Each pixel is the same however large that part is.

use crate::color::{oklab_from_rec_2020, to_rec_2020};
use crate::error::Abandoned;
use crate::image::{Image, LinearRec2020, Oklab};
use crate::part::Part;
use crate::reduce::{Grid, Pixels};
use crate::sensor::Turn;
use crate::workers::Workers;

/// How much a turned photo may stick out of the image, in pixels. Without this, rounding could make the image a pixel larger.
const ROUNDING: f64 = 1e-6;

/// An angle, positive clockwise, as its cosine and sine.
///
/// They are calculated from sums and products only, so that they are the same on every system. At whole quarter turns they
/// are exact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Angle {
    pub(crate) cos: f64,
    pub(crate) sin: f64,
    /// The turn that it is, if it is made of whole quarter turns.
    pub(crate) quarters: Option<Turn>,
}

impl Angle {
    /// This many degrees, which must be finite.
    pub(crate) fn of(degrees: f32) -> Self {
        let degrees = f64::from(degrees);
        let quarters = (degrees / 90.0).round();
        // Exact, and at most 45 degrees either way.
        let rest = degrees - 90.0 * quarters;
        let x = rest * (std::f64::consts::PI / 180.0);
        let square = x * x;
        // The Taylor series. The first terms left out are below 1e-18 here.
        let series = |last: u32, first: u32| {
            let mut sum = 1.0;
            let mut n = last;
            while n > first {
                sum = 1.0 - square / f64::from(n * (n - 1)) * sum;
                n -= 2;
            }
            sum
        };
        let (cos, sin) = (series(18, 0), x * series(19, 1));
        let (cos, sin, turn) = match (quarters as i64).rem_euclid(4) {
            0 => (cos, sin, Turn::None),
            1 => (-sin, cos, Turn::Clockwise),
            2 => (-cos, -sin, Turn::Half),
            _ => (sin, -cos, Turn::Counterclockwise),
        };
        Self {
            cos,
            sin,
            quarters: (rest == 0.0).then_some(turn),
        }
    }

    /// This offset after turning it.
    pub(crate) fn turn(&self, [across, down]: [f64; 2]) -> [f64; 2] {
        [
            self.cos * across - self.sin * down,
            self.sin * across + self.cos * down,
        ]
    }

    /// This offset before it was turned.
    pub(crate) fn turn_back(&self, [across, down]: [f64; 2]) -> [f64; 2] {
        [
            self.cos * across + self.sin * down,
            self.cos * down - self.sin * across,
        ]
    }
}

/// How the photo lies in an image of the edit chain. Places are in pixels from the top left corner, so the middle of the first
/// pixel is at (0.5, 0.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The width and height of the whole upright photo.
    photo: (usize, usize),
    /// By how much the photo is turned altogether.
    cos: f64,
    sin: f64,
    /// The width and height of the image.
    size: (usize, usize),
}

impl Pose {
    /// That of an upright photo with this width and height, which is the image itself.
    pub(crate) fn upright(photo: (usize, usize)) -> Self {
        Self {
            photo,
            cos: 1.0,
            sin: 0.0,
            size: photo,
        }
    }

    /// The same turned by this angle more.
    pub(crate) fn turned(&self, angle: &Angle) -> Self {
        if angle.quarters == Some(Turn::None) {
            return *self;
        }
        let [cos, sin] = angle.turn([self.cos, self.sin]);
        let (width, height) = (self.photo.0 as f64, self.photo.1 as f64);
        let side = |across: f64| ((across - ROUNDING).ceil() as usize).max(1);
        Self {
            photo: self.photo,
            cos,
            sin,
            size: (
                side(width * cos.abs() + height * sin.abs()),
                side(width * sin.abs() + height * cos.abs()),
            ),
        }
    }

    /// The width and height of the whole upright photo.
    pub fn photo(&self) -> (usize, usize) {
        self.photo
    }

    /// The width and height of the image. All of it need not have been calculated.
    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// Where this place of the whole upright photo is in the image. Later edits keep their positions in the photo, so
    /// that they stay on the same part of the picture when a compose edit changes.
    pub fn from_photo(&self, place: [f64; 2]) -> [f64; 2] {
        let (photo, image) = (middle(self.photo), middle(self.size));
        let angle = self.angle();
        plus(image, angle.turn(minus(place, photo)))
    }

    /// Which place of the whole upright photo is at this one of the image. Outside the photo, it is one that the photo
    /// would have if it were larger.
    pub fn to_photo(&self, place: [f64; 2]) -> [f64; 2] {
        let (photo, image) = (middle(self.photo), middle(self.size));
        plus(photo, self.angle().turn_back(minus(place, image)))
    }

    fn angle(&self) -> Angle {
        Angle {
            cos: self.cos,
            sin: self.sin,
            quarters: None,
        }
    }

    /// Whether the photo lies more on its side than upright or upside down.
    pub(crate) fn is_across(&self) -> bool {
        self.sin.abs() > self.cos.abs() + ROUNDING
    }

    /// Whether the photo fills the image.
    pub(crate) fn is_filled(&self) -> bool {
        self.sin == 0.0 || self.cos == 0.0
    }

    /// Whether the middle of this pixel of the image lies in the photo.
    pub(crate) fn shows_photo(&self, column: usize, row: usize) -> bool {
        let [x, y] = self.to_photo([column as f64 + 0.5, row as f64 + 0.5]);
        let (width, height) = (self.photo.0 as f64, self.photo.1 as f64);
        (0.0..=width).contains(&x) && (0.0..=height).contains(&y)
    }
}

/// The middle of an image with this width and height.
fn middle((width, height): (usize, usize)) -> [f64; 2] {
    [width as f64 / 2.0, height as f64 / 2.0]
}

fn plus(one: [f64; 2], other: [f64; 2]) -> [f64; 2] {
    [one[0] + other[0], one[1] + other[1]]
}

fn minus(one: [f64; 2], other: [f64; 2]) -> [f64; 2] {
    [one[0] - other[0], one[1] - other[1]]
}

/// What one compose edit turns: the image it receives, by its own angle.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Turning {
    angle: Angle,
    /// The width and height of the image before.
    from: (usize, usize),
    /// And after.
    to: (usize, usize),
}

impl Turning {
    /// Turning an image with the pose `from` by this angle, which gives the pose `to`.
    pub(crate) fn new(angle: Angle, from: &Pose, to: &Pose) -> Self {
        Self {
            angle,
            from: from.size,
            to: to.size,
        }
    }

    /// The angle.
    pub(crate) fn angle(&self) -> Angle {
        self.angle
    }

    /// Where this place of the image before is in the one after.
    pub(crate) fn place_after(&self, place: [f64; 2]) -> [f64; 2] {
        let offset = self.angle.turn(minus(place, middle(self.from)));
        plus(middle(self.to), offset)
    }

    /// Where this place of the image after was in the one before.
    pub(crate) fn place_before(&self, place: [f64; 2]) -> [f64; 2] {
        let offset = self.angle.turn_back(minus(place, middle(self.to)));
        plus(middle(self.from), offset)
    }

    /// Which pixels of the image before are needed for these of the image after. They are about as large.
    pub(crate) fn needed(&self, after: &Pixels) -> Pixels {
        if let Some(turn) = self.angle.quarters {
            let (grid, part) = after.grid.before_turn(turn, &after.part);
            return Pixels { grid, part };
        }
        let steps = after.grid.axes().map(|axis| axis.step);
        let side = |side: usize, step: f64| (side as f64 / step).round() as usize;
        let size = (side(self.from.0, steps[0]), side(self.from.1, steps[1]));
        let grid = Grid::new(self.from, Part::whole(self.from), size);
        let (columns, rows) = self.range_before(after, &grid);
        let size = grid.whole();
        let (left, right) = mirrored_range(columns, size.0);
        let (top, bottom) = mirrored_range(rows, size.1);
        let part = Part {
            left,
            top,
            width: right + 1 - left,
            height: bottom + 1 - top,
        };
        Pixels { grid, part }
    }

    /// The first and last column and row on this grid of the image before that any of these pixels is mixed from. They can
    /// lie outside it.
    fn range_before(&self, after: &Pixels, grid: &Grid) -> ((i64, i64), (i64, i64)) {
        let (part, [across, down]) = (after.part, after.grid.axes());
        let [columns, rows] = grid.axes();
        let mut ranges = [(f64::INFINITY, f64::NEG_INFINITY); 2];
        // The furthest ones belong to the corners.
        for column in [part.left, part.right() - 1] {
            for row in [part.top, part.bottom() - 1] {
                let [x, y] = self.place_before([across.middle(column), down.middle(row)]);
                for (range, at) in ranges.iter_mut().zip([columns.at(x), rows.at(y)]) {
                    *range = (range.0.min(at), range.1.max(at));
                }
            }
        }
        // One more than are mixed, since rounding can take a place between the corners a little further.
        let whole = |(first, last): (f64, f64)| (first.floor() as i64 - 2, last.floor() as i64 + 3);
        (whole(ranges[0]), whole(ranges[1]))
    }

    /// The pixels `to` of the turned image, from an image that has the pixels `from`, which hold those that
    /// [`needed`](Self::needed) gives. Quarter turns move pixels without changing them. Any other angle mixes the light of 4 x 4
    /// pixels for each new one, with the Catmull-Rom kernel. No value is limited.
    pub(crate) fn apply(
        &self,
        image: Image<Oklab>,
        from: &Pixels,
        to: &Pixels,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        if let Some(turn) = self.angle.quarters {
            let needed = self.needed(to).part.within(&from.part);
            return image.part(&needed, workers)?.turned(turn, workers);
        }
        let light = to_rec_2020(image, workers)?;
        let source = Source::new(&light, from);
        // A step to the right and one down on the new image go the same way in the old one everywhere.
        let [across, down] = to.grid.axes();
        let [columns, rows] = source.axes;
        let start = self.place_before([across.middle(0), down.middle(0)]);
        let start = [columns.at(start[0]), rows.at(start[1])];
        let steps = [[across.step, 0.0], [0.0, down.step]]
            .map(|step| self.angle.turn_back(step))
            .map(|[x, y]| [x / columns.step, y / rows.step]);
        let width = to.part.width;
        let mut pixels = vec![[0.0; 3]; width * to.part.height];
        workers.share_rows(&mut pixels, width, |first, rows| {
            for (row, pixels) in (to.part.top + first..).zip(rows.chunks_exact_mut(width)) {
                let row = plus(start, steps[1].map(|step| step * row as f64));
                for (column, pixel) in (to.part.left..).zip(pixels) {
                    let place = plus(row, steps[0].map(|step| step * column as f64));
                    *pixel = oklab_from_rec_2020(source.mixed(place));
                }
            }
        })?;
        Ok(Image::from_complete_rows(width, pixels))
    }
}

/// An image to mix pixels from, which has a part of all pixels that there are.
struct Source<'a> {
    pixels: &'a [[f32; 3]],
    part: Part,
    /// How many pixels there are in a row and a column of all of it.
    size: (usize, usize),
    axes: [crate::reduce::Axis; 2],
}

impl<'a> Source<'a> {
    fn new(image: &'a Image<LinearRec2020>, has: &Pixels) -> Self {
        Self {
            pixels: image.pixels(),
            part: has.part,
            size: has.grid.whole(),
            axes: has.grid.axes(),
        }
    }

    /// The light at this place, counted in pixels from the middle of the first one.
    fn mixed(&self, [x, y]: [f64; 2]) -> [f32; 3] {
        let (left, top) = (x.floor(), y.floor());
        let across = weights((x - left) as f32);
        let down = weights((y - top) as f32);
        let (left, top) = (left as i64 - 1, top as i64 - 1);
        let (first_column, first_row) = (self.part.left as i64, self.part.top as i64);
        let is_inside = left >= first_column
            && top >= first_row
            && left + 4 <= self.part.right() as i64
            && top + 4 <= self.part.bottom() as i64;
        let mut sum = [0.0; 4];
        if is_inside {
            let mut start = (top - first_row) as usize * self.part.width;
            start += (left - first_column) as usize;
            for weight in down {
                let row = &self.pixels[start..][..4];
                add_row(&mut sum, [row[0], row[1], row[2], row[3]], &across, weight);
                start += self.part.width;
            }
        } else {
            let columns = [0, 1, 2, 3].map(|at| mirrored(left + at, self.size.0) - self.part.left);
            for (at, weight) in (top..).zip(down) {
                let row = mirrored(at, self.size.1) - self.part.top;
                let row = &self.pixels[row * self.part.width..][..self.part.width];
                add_row(&mut sum, columns.map(|column| row[column]), &across, weight);
            }
        }
        let [red, green, blue, _] = sum;
        [red, green, blue]
    }
}

/// Adds four pixels of a row, each with its weight times that of the row. A fourth number beside each color lets the processor
/// work on all of them at once.
fn add_row(sum: &mut [f32; 4], pixels: [[f32; 3]; 4], across: &[f32; 4], down: f32) {
    let [one, two, three, four] = pixels.map(|[red, green, blue]| [red, green, blue, 0.0]);
    for (at, sum) in sum.iter_mut().enumerate() {
        let row = one[at] * across[0]
            + two[at] * across[1]
            + three[at] * across[2]
            + four[at] * across[3];
        *sum += row * down;
    }
}

/// How much each of four pixels in a row counts for a place between the middle two, which is this far from the first of those.
/// It is the kernel of `reduce::catmull_rom`, written for the four distances at once. The sum is 1.
fn weights(t: f32) -> [f32; 4] {
    [
        ((-0.5 * t + 1.0) * t - 0.5) * t,
        (1.5 * t - 2.5) * t * t + 1.0,
        ((-1.5 * t + 2.0) * t + 0.5) * t,
        (0.5 * t - 0.5) * t * t,
    ]
}

/// The pixel that a place in a line of so many shows, if the line goes on mirrored at its first and last pixel, without repeating them.
fn mirrored(at: i64, count: usize) -> usize {
    let last = count as i64 - 1;
    if last == 0 {
        return 0;
    }
    let within = at.rem_euclid(2 * last);
    within.min(2 * last - within) as usize
}

/// The first and last pixel that the places from `first` to `last` show in such a line.
fn mirrored_range((first, last): (i64, i64), count: usize) -> (usize, usize) {
    let end = count as i64 - 1;
    // Beyond one mirrored line, everything shows.
    if first < -end || last > 2 * end || (first < 0 && last > end) {
        return (0, count - 1);
    }
    let (from, to) = (mirrored(first, count), mirrored(last, count));
    if first < 0 && last >= 0 {
        return (0, from.max(to));
    }
    if first <= end && last > end {
        return (from.min(to), count - 1);
    }
    (from.min(to), from.max(to))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::reduce::catmull_rom;

    /// Every pixel of an image of this size.
    fn all(size: (usize, usize)) -> Pixels {
        Pixels {
            grid: Grid::full(size),
            part: Part::whole(size),
        }
    }

    /// An image whose pixels are all different, also between its rows.
    fn busy((width, height): (usize, usize)) -> Result<Image<Oklab>, Box<dyn Error>> {
        let pixels = (0..width * height).map(|at| {
            let light = (at * 7919 % 1009) as f32 / 800.0;
            [light, 0.1 * light, 0.05 - 0.1 * light]
        });
        Ok(Image::new(width, pixels.collect()).ok_or("no image")?)
    }

    /// All of an upright image turned by this angle, with its pose.
    fn turned(
        image: &Image<Oklab>,
        degrees: f32,
        workers: &Workers,
    ) -> Result<(Image<Oklab>, Pose), Abandoned> {
        let before = Pose::upright((image.width(), image.height()));
        let angle = Angle::of(degrees);
        let after = before.turned(&angle);
        let turning = Turning::new(angle, &before, &after);
        let (from, to) = (all(before.size), all(after.size));
        let image = turning.apply(image.clone(), &from, &to, workers)?;
        Ok((image, after))
    }

    #[test]
    fn test_angle_is_exact_at_quarter_turns_and_close_elsewhere() {
        for (degrees, cos, sin) in [
            (0.0, 1.0, 0.0),
            (90.0, 0.0, 1.0),
            (-90.0, 0.0, -1.0),
            (180.0, -1.0, 0.0),
            (-180.0, -1.0, 0.0),
        ] {
            let angle = Angle::of(degrees);
            assert_eq!((angle.cos, angle.sin), (cos, sin), "{degrees}");
            assert!(angle.quarters.is_some());
        }
        for step in -1800..=1800 {
            let degrees = step as f32 / 10.0 + 0.03;
            let (angle, radians) = (Angle::of(degrees), f64::from(degrees).to_radians());
            assert!((angle.cos - radians.cos()).abs() < 1e-15, "{degrees}");
            assert!((angle.sin - radians.sin()).abs() < 1e-15, "{degrees}");
            assert!(angle.quarters.is_none());
        }
        // The same bits on every system.
        let angle = Angle::of(30.0);
        assert_eq!(
            (angle.cos, angle.sin),
            (0.866_025_403_784_438_7, 0.499_999_999_999_999_94)
        );
        assert!(Angle::of(f32::MIN_POSITIVE).quarters.is_none());
    }

    #[test]
    fn test_pose_turns_clockwise_around_the_middle() {
        let upright = Pose::upright((60, 40));
        let quarter = upright.turned(&Angle::of(90.0));
        assert_eq!(quarter.size(), (40, 60));
        // The photo's top left corner goes to the top right.
        assert_eq!(quarter.from_photo([0.0, 0.0]), [40.0, 0.0]);
        assert_eq!(quarter.to_photo([40.0, 60.0]), [60.0, 0.0]);
        let diagonal = upright.turned(&Angle::of(45.0));
        // 100 / sqrt(2) is 70.7.
        assert_eq!(diagonal.size(), (71, 71));
        assert_eq!(diagonal.from_photo([30.0, 20.0]), [35.5, 35.5]);
        assert!(!diagonal.is_across() && !diagonal.is_filled());
        assert!(upright.turned(&Angle::of(-45.1)).is_across());
        assert!(!upright.turned(&Angle::of(135.1)).is_across());
        for pose in [quarter, diagonal, diagonal.turned(&Angle::of(-12.3))] {
            for place in [[0.0, 0.0], [60.0, 13.0], [-500.0, 1e6]] {
                let [x, y] = pose.to_photo(pose.from_photo(place));
                assert!((x - place[0]).abs() < 1e-8 && (y - place[1]).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn test_pose_of_many_turns_does_not_grow() {
        let upright = Pose::upright((6000, 4000));
        let mut pose = upright;
        for _ in 0..1000 {
            pose = pose.turned(&Angle::of(45.0));
            assert!(pose.size().0 <= 7212 && pose.size().1 <= 7212);
        }
        assert_eq!(pose.size(), upright.size());
        let back = upright.turned(&Angle::of(7.3)).turned(&Angle::of(-7.3));
        assert_eq!(back.size(), upright.size());
    }

    #[test]
    fn test_weights_are_those_of_the_kernel() {
        for step in 0..=1000 {
            let t = step as f32 / 1000.0;
            let found = weights(t);
            for (at, weight) in found.iter().enumerate() {
                let expected = catmull_rom(at as f64 - 1.0 - f64::from(t));
                assert!((f64::from(*weight) - expected).abs() < 1e-6, "{t}, {at}");
            }
            assert!((found.iter().sum::<f32>() - 1.0).abs() < 3e-7);
        }
    }

    #[test]
    fn test_mirrored_range_holds_all_that_shows() {
        assert_eq!(
            [-2, -1, 0, 3, 4, 6, 7].map(|at| mirrored(at, 4)),
            [2, 1, 0, 3, 2, 0, 1]
        );
        for count in 1..8 {
            for first in -20..20 {
                for last in first..20 {
                    let shown: Vec<usize> = (first..=last).map(|at| mirrored(at, count)).collect();
                    let (start, range_end) = mirrored_range((first, last), count);
                    assert!(range_end < count);
                    assert!(shown.iter().all(|at| (start..=range_end).contains(at)));
                    // It holds no more, unless it goes further than one mirrored line or meets both ends.
                    let expected = (shown.iter().min(), shown.iter().max());
                    let end = count as i64 - 1;
                    let is_short = first >= -end && last <= 2 * end && (first >= 0 || last <= end);
                    assert!(!is_short || expected == (Some(&start), Some(&range_end)));
                }
            }
        }
    }

    #[test]
    fn test_four_quarter_turns_give_back_every_bit() -> Result<(), Box<dyn Error>> {
        let (image, workers) = (busy((31, 22))?, Workers::all());
        for degrees in [90.0, -90.0] {
            let mut image = image.clone();
            for number in 1..=4 {
                image = turned(&image, degrees, &workers)?.0;
                let size = if number % 2 == 0 { (31, 22) } else { (22, 31) };
                assert_eq!((image.width(), image.height()), size);
            }
            assert_eq!(image, busy((31, 22))?);
        }
        for degrees in [180.0, -180.0] {
            let half = turned(&image, degrees, &workers)?.0;
            assert!(half.pixels().iter().eq(image.pixels().iter().rev()));
        }
        Ok(())
    }

    #[test]
    fn test_any_angle_keeps_a_flat_image_flat_and_above_white() -> Result<(), Box<dyn Error>> {
        for color in [[0.6, 0.004, -0.003], [2.5, 0.1, 0.1], [-0.2, 0.0, 0.0]] {
            let image = Image::<Oklab>::new(57, vec![color; 57 * 33]).ok_or("no image")?;
            for degrees in [0.1, 3.0, 45.0, 88.8, -60.0, 179.9] {
                let (turned, _) = turned(&image, degrees, &Workers::all())?;
                for pixel in turned.pixels() {
                    for (value, expected) in pixel.iter().zip(color) {
                        assert!((value - expected).abs() < 5e-6, "{degrees}: {pixel:?}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_any_angle_puts_each_place_where_the_pose_says() -> Result<(), Box<dyn Error>> {
        // Light that rises evenly to the right and down, which the kernel gives back exactly.
        let size = (80, 50);
        let light = |x: f64, y: f64| (1.0 + 0.01 * x + 0.02 * y) as f32;
        let pixels = (0..80 * 50).map(|at| {
            let value = light((at % 80) as f64 + 0.5, (at / 80) as f64 + 0.5);
            oklab_from_rec_2020([value, 1.0, 0.5])
        });
        let image = Image::<Oklab>::new(80, pixels.collect()).ok_or("no image")?;
        for degrees in [0.3, 7.0, 45.0, 100.0, -170.0] {
            let (turned, pose) = turned(&image, degrees, &Workers::all())?;
            assert_eq!((turned.width(), turned.height()), pose.size());
            let red = to_rec_2020(turned, &Workers::all())?;
            let mut count = 0;
            for (at, [red, ..]) in red.pixels().iter().enumerate() {
                let place = [at % pose.size.0, at / pose.size.0].map(|side| side as f64 + 0.5);
                let [x, y] = pose.to_photo(place);
                // At the borders, the mirrored light does not rise evenly.
                if (2.0..size.0 as f64 - 2.0).contains(&x) && (2.0..48.0).contains(&y) {
                    assert!((red - light(x, y)).abs() < 2e-5, "{degrees}, {place:?}");
                    count += 1;
                }
            }
            assert!(count > 3000);
        }
        Ok(())
    }

    #[test]
    fn test_part_of_a_turned_image_equals_that_part_of_all_of_it() -> Result<(), Box<dyn Error>> {
        let (size, workers) = ((67, 41), Workers::all());
        let image = busy(size)?;
        for degrees in [0.01, 5.0, 33.3, 45.0, 90.0, 121.0, 180.0, -90.0, -2.0] {
            let (whole, pose) = turned(&image, degrees, &workers)?;
            let turning = Turning::new(Angle::of(degrees), &Pose::upright(size), &pose);
            let (width, height) = pose.size();
            // Each corner, each border and the middle, also where nothing of the photo is.
            for left in [0, width / 3, width - 9] {
                for top in [0, height / 2, height - 7] {
                    let part = Part {
                        left,
                        top,
                        width: 9,
                        height: 7,
                    };
                    let to = Pixels {
                        grid: Grid::full(pose.size()),
                        part,
                    };
                    let from = turning.needed(&to);
                    let source = image.part(&from.part, &workers)?;
                    let found = turning.apply(source, &from, &to, &workers)?;
                    assert!(found == whole.part(&part, &workers)?, "{degrees}, {part:?}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_outside_the_photo_is_its_mirror_image() -> Result<(), Box<dyn Error>> {
        // With half a turn and a little, rows beside the photo show those inside.
        let image = busy((40, 40))?;
        let (turned, pose) = turned(&image, 45.0, &Workers::all())?;
        let (width, _) = pose.size();
        let shown = |at: usize| pose.shows_photo(at % width, at / width);
        let count = (0..turned.pixels().len()).filter(|at| shown(*at)).count();
        assert!((1570..=1630).contains(&count), "{count}");
        let most = image
            .pixels()
            .iter()
            .map(|pixel| pixel[0])
            .fold(0.0, f32::max);
        for pixel in turned.pixels() {
            // Nothing is black or runs away there.
            assert!(pixel[0].is_finite() && pixel[0] > -1.0 && pixel[0] < 1.5 * most);
        }
        let corner = turned.pixels()[0];
        assert_ne!(corner, [0.0; 3]);
        Ok(())
    }
}
