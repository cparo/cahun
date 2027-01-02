//! The tone curve edit.
//!
//! A curve comes from the user, a preset or the starting curves. It must never be derived from a
//! display or from viewing conditions, which is a condition of its patent approval (ADR-0092), nor from a photo or its
//! histogram, which is Cahun's own rule (ADR-0142). See `docs/architecture/editing.md` "Tone curve".

use crate::bezier::{Sample, Sampled, Segment};
use crate::error::{Abandoned, CurveError, EditError};
use crate::image::{Image, Oklab};
use crate::near_black::color_share;
use crate::setting::NumberSetting;
use crate::starting_curve::starting_points;
use crate::workers::Workers;

/// The lowest lightness that is looked up on the curve, about 30 stops below white. Anything lower,
/// negative values included, is moved by as much as this is, so that there is no jump at zero.
const DARKEST: f32 = 0.001;

/// The most stops above white that the curve takes or gives. No photo comes near it. It keeps the numbers
/// finite when steep curves are applied one after another.
const BRIGHTEST: f32 = 96.0;

/// How far out of line a point's two handles may be when they are not split, in degrees. It allows for
/// numbers rounded by hand.
const OUT_OF_LINE: f64 = 1.0;

/// A place on the curve's grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    /// Input, in stops relative to white.
    pub input: f32,
    /// Output, in stops relative to white.
    pub output: f32,
}

impl Position {
    /// The position with this input and output.
    pub const fn new(input: f32, output: f32) -> Self {
        Self { input, output }
    }
}

/// A point that the curve goes through, and the handles that shape it on either side. Handles are
/// positions, not distances from the point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    /// Where the point is.
    pub at: Position,
    /// The handle toward the point before. Every point but the first has one.
    pub left: Option<Position>,
    /// The handle toward the point after. Every point but the last has one.
    pub right: Option<Position>,
    /// Whether the user split the two handles, so that the curve may have a corner here.
    pub split: bool,
}

impl CurvePoint {
    /// Every position the point has.
    fn positions(&self) -> impl Iterator<Item = Position> {
        [Some(self.at), self.left, self.right].into_iter().flatten()
    }

    /// Whether the two handles point in opposite directions, or nearly so. A handle at the point itself has
    /// no direction, so it suits any other. Only a point with split handles may have others.
    pub fn is_in_line(&self) -> bool {
        let (Some(left), Some(right)) = (self.left, self.right) else {
            return true;
        };
        let direction = |from: Position, to: Position| {
            let run = f64::from(to.input) - f64::from(from.input);
            let rise = f64::from(to.output) - f64::from(from.output);
            (run, rise)
        };
        let (run, rise) = direction(left, self.at);
        let (next_run, next_rise) = direction(self.at, right);
        let cross = run * next_rise - rise * next_run;
        let dot = run * next_run + rise * next_rise;
        // Gives 0 when either has no length.
        cross.atan2(dot).abs() <= OUT_OF_LINE.to_radians()
    }

    /// Whether a curve may go from this point to `next`: both have the handles for it, all of it is on the grid, and
    /// the output is a function of the input that falls only if it may. Whether each point's own handles are in line is
    /// another question.
    pub fn can_reach(&self, next: &Self, allow_falling: bool) -> bool {
        let positions = [Some(self.at), self.right, next.left, Some(next.at)];
        let on_grid = |position: Position| {
            let values = [position.input, position.output];
            values.iter().all(|v| ToneCurve::GRID.check(*v).is_ok())
        };
        positions.iter().all(|at| at.is_some_and(on_grid))
            && ToneCurve::segment_problem(self, next, 1, allow_falling).is_none()
    }

    /// Divides the curve from this point to `next` in two without changing its shape, `share` of the way along it, from
    /// 0 to 1. Gives this point, the one between and the next, whose handles then suit the two parts. `None` if one of
    /// the two points lacks the handle toward the other.
    pub fn divided(&self, next: &Self, share: f64) -> Option<[Self; 3]> {
        let (before, after) = segment(self, next)?.divided(share);
        let position = |part: &Segment, at: usize| {
            Position::new(part.input[at] as f32, part.output[at] as f32)
        };
        let between = Self {
            at: position(&after, 0),
            left: Some(position(&before, 2)),
            right: Some(position(&after, 1)),
            split: false,
        };
        let this = Self {
            right: Some(position(&before, 1)),
            ..*self
        };
        let next = Self {
            left: Some(position(&after, 2)),
            ..*next
        };
        Some([this, between, next])
    }
}

/// An edit that sets the output lightness for each input lightness, both in stops relative to white.
#[derive(Debug, Clone, PartialEq)]
pub struct ToneCurve {
    version: u32,
    points: Vec<CurvePoint>,
    allow_falling: bool,
    chroma: f32,
}

impl ToneCurve {
    /// The versions of this edit, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// The stops, relative to white, that the grid covers for both input and output. A curve always sets both,
    /// so the default here is never used.
    pub const GRID: NumberSetting = NumberSetting {
        min: -12.0,
        max: 4.0,
        default: 0.0,
    };

    /// The fewest points a curve has: its two ends.
    pub const MIN_POINTS: usize = 2;

    /// The most points a curve may have, with its two ends.
    pub const MAX_POINTS: usize = 16;

    /// How far chroma follows the curve's slope.
    pub const CHROMA: NumberSetting = NumberSetting {
        min: 0.0,
        max: 1.0,
        default: 1.0,
    };

    /// A tone curve of this version, with these settings. Everything is kept as given.
    ///
    /// # Errors
    ///
    /// When there is no such version, a setting is out of range, or the points do not make a curve. Of
    /// several problems with the points, this gives the first that [`ToneCurve::problems`] finds.
    pub fn new(
        version: u32,
        points: Vec<CurvePoint>,
        allow_falling: bool,
        chroma: f32,
    ) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        let chroma = Self::CHROMA.check(chroma)?;
        let read: Vec<Option<CurvePoint>> = points.iter().copied().map(Some).collect();
        if let Some(problem) = Self::problems(&read, allow_falling).first() {
            return Err(EditError::BadCurve(*problem));
        }
        Ok(Self {
            version,
            points,
            allow_falling,
            chroma,
        })
    }

    /// Everything that keeps these points from making a curve, in their order. A point that is `None`
    /// could not be read. It is counted, and the others are checked without it.
    pub fn problems(points: &[Option<CurvePoint>], allow_falling: bool) -> Vec<CurveError> {
        let count = points.len();
        if !(Self::MIN_POINTS..=Self::MAX_POINTS).contains(&count) {
            return vec![CurveError::PointCount(count)];
        }
        let mut problems = Vec::new();
        for (number, point) in (1..).zip(points) {
            let Some(point) = point else { continue };
            problems.extend(Self::point_problems(point, number, count));
            if let Some(Some(next)) = points.get(number) {
                problems.extend(Self::segment_problem(point, next, number, allow_falling));
            }
        }
        problems
    }

    /// What is wrong with one point by itself, the `number`th of `count`.
    fn point_problems(point: &CurvePoint, number: usize, count: usize) -> Vec<CurveError> {
        let (first, last) = (number == 1, number == count);
        let input = point.at.input;
        let outside = point
            .positions()
            .flat_map(|position| [position.input, position.output])
            .find(|value| Self::GRID.check(*value).is_err());
        [
            outside.map(|value| CurveError::OffGrid(number, value)),
            (first && input != Self::GRID.min).then_some(CurveError::FirstInput),
            (last && input != Self::GRID.max).then_some(CurveError::LastInput(number)),
            (first && point.left.is_some()).then_some(CurveError::HandleBeforeFirst),
            (last && point.right.is_some()).then_some(CurveError::HandleAfterLast(number)),
            (!first && point.left.is_none()).then_some(CurveError::NoLeftHandle(number)),
            (!last && point.right.is_none()).then_some(CurveError::NoRightHandle(number)),
            (!point.split && !point.is_in_line()).then_some(CurveError::OutOfLine(number)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// What is wrong with the curve from one point, the `number`th, to the next.
    fn segment_problem(
        point: &CurvePoint,
        next: &CurvePoint,
        number: usize,
        allow_falling: bool,
    ) -> Option<CurveError> {
        // Written so that it also rejects NaN.
        let forward = next.at.input > point.at.input;
        if !forward {
            return Some(CurveError::OutOfOrder(number));
        }
        let segment = segment(point, next)?;
        if !segment.is_function() {
            return Some(CurveError::TurnsBack(number));
        }
        (segment.falls() && !allow_falling).then_some(CurveError::Falls(number))
    }

    /// Which version of the edit this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// The points, in the order of their inputs.
    pub fn points(&self) -> &[CurvePoint] {
        &self.points
    }

    /// Whether the curve may fall, so that brighter input gives darker output.
    pub fn allow_falling(&self) -> bool {
        self.allow_falling
    }

    /// How far chroma follows the curve's slope.
    pub fn chroma(&self) -> f32 {
        self.chroma
    }

    /// Whether it is the straight line on which every output is its input.
    pub(crate) fn changes_nothing(&self) -> bool {
        let mut positions = self.points.iter().flat_map(CurvePoint::positions);
        positions.all(|position| position.input == position.output)
    }

    /// The image with this edit applied.
    pub(crate) fn apply(
        &self,
        image: Image<Oklab>,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        if self.changes_nothing() {
            // Not even by rounding.
            return Ok(image);
        }
        let Some(mapping) = Mapping::new(self) else {
            return Ok(image);
        };
        image.map(workers, |pixel| mapping.change(pixel))
    }

    /// The curve a photo opens with, given how many stops above white its file can record.
    pub(crate) fn starting(highlight_room: f32) -> Self {
        Self {
            points: starting_points(highlight_room),
            ..Self::default()
        }
    }
}

/// The newest version, as a straight line that changes nothing, with every other setting at its default.
impl Default for ToneCurve {
    fn default() -> Self {
        let NumberSetting { min, max, .. } = Self::GRID;
        let third = (max - min) / 3.0;
        let on_line = |stops| Position::new(stops, stops);
        Self {
            version: 1,
            points: vec![
                CurvePoint {
                    at: on_line(min),
                    left: None,
                    right: Some(on_line(min + third)),
                    split: false,
                },
                CurvePoint {
                    at: on_line(max),
                    left: Some(on_line(max - third)),
                    right: None,
                    split: false,
                },
            ],
            allow_falling: false,
            chroma: Self::CHROMA.default,
        }
    }
}

/// The curve between two points, if they have the handles for it.
fn segment(point: &CurvePoint, next: &CurvePoint) -> Option<Segment> {
    let positions = [point.at, point.right?, next.left?, next.at];
    Some(Segment {
        input: positions.map(|position| f64::from(position.input)),
        output: positions.map(|position| f64::from(position.output)),
    })
}

/// A tone curve made ready to apply to many pixels.
struct Mapping {
    /// The curve between its ends.
    segments: Vec<Sampled>,
    /// The output and slope at the dark end.
    dark: Sample,
    /// The output and slope at the bright end.
    bright: Sample,
    /// How far lightness below [`DARKEST`] is moved.
    lift: f32,
    chroma: f32,
}

impl Mapping {
    /// `None` only for a curve without segments, which [`ToneCurve::new`] refuses.
    fn new(curve: &ToneCurve) -> Option<Self> {
        let pairs = curve.points.windows(2);
        let segments: Vec<Sampled> = pairs
            .filter_map(|pair| Some(segment(&pair[0], &pair[1])?.sample()))
            .collect();
        let mut mapping = Self {
            dark: segments.first()?.first(),
            bright: segments.last()?.last(),
            segments,
            lift: 0.0,
            chroma: curve.chroma,
        };
        mapping.lift = lightness(mapping.look_up(stops(DARKEST)).output) - DARKEST;
        Some(mapping)
    }

    /// The output and slope for any input, all in stops.
    fn look_up(&self, input: f32) -> Sample {
        let NumberSetting { min, max, .. } = ToneCurve::GRID;
        let beyond = |end: Sample, distance: f32| Sample {
            output: end.output + end.slope * distance,
            slope: end.slope,
        };
        if input < min {
            let sample = beyond(self.dark, input - min);
            if sample.output > max {
                // Only a falling dark end gets here, and it stops rising.
                return Sample {
                    output: max,
                    slope: 0.0,
                };
            }
            return sample;
        }
        let segment = self.segments.iter().find(|segment| input <= segment.end);
        match segment {
            Some(segment) => segment.look_up(input),
            None => {
                let sample = beyond(self.bright, input.min(BRIGHTEST) - max);
                Sample {
                    output: sample.output.min(BRIGHTEST),
                    ..sample
                }
            }
        }
    }

    /// The new color of a pixel.
    fn change(&self, [old, a, b]: [f32; 3]) -> [f32; 3] {
        if old <= DARKEST {
            return [old + self.lift, a, b];
        }
        let Sample { output, slope } = self.look_up(stops(old));
        let new = lightness(output);
        let share = self.chroma * color_share(old);
        // The slope of plain lightness, which is what chroma follows.
        let plain_slope = slope * new / old;
        let factor = 1.0 + share * (plain_slope - 1.0);
        [new, a * factor, b * factor]
    }
}

/// An Oklab lightness above 0 in stops relative to white. Lightness grows with the cube root of light.
pub(crate) fn stops(lightness: f32) -> f32 {
    3.0 * lightness.log2()
}

/// The Oklab lightness this many stops from white.
fn lightness(stops: f32) -> f32 {
    (stops / 3.0).exp2()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// A point with both handles.
    fn point(left: [f32; 2], at: [f32; 2], right: [f32; 2]) -> CurvePoint {
        let [left, at, right] = [left, at, right].map(|[x, y]| Position::new(x, y));
        CurvePoint {
            at,
            left: Some(left),
            right: Some(right),
            split: false,
        }
    }

    /// The point at the dark end.
    fn dark(output: f32, handle: [f32; 2]) -> CurvePoint {
        CurvePoint {
            left: None,
            ..point([0.0; 2], [-12.0, output], handle)
        }
    }

    /// The point at the bright end.
    fn bright(handle: [f32; 2], output: f32) -> CurvePoint {
        CurvePoint {
            right: None,
            ..point(handle, [4.0, output], [0.0; 2])
        }
    }

    /// A straight line between these outputs at the two ends.
    fn line(from: f32, to: f32, chroma: f32) -> Result<ToneCurve, EditError> {
        let at = |share: f32| [-12.0 + 16.0 * share, from + (to - from) * share];
        let points = vec![dark(from, at(0.25)), bright(at(0.75), to)];
        ToneCurve::new(1, points, to < from, chroma)
    }

    /// One pixel with this edit applied.
    fn apply(curve: &ToneCurve, pixel: [f32; 3]) -> Result<[f32; 3], Box<dyn Error>> {
        let image = Image::new(1, vec![pixel]).ok_or("no image")?;
        Ok(curve.apply(image, &Workers::all())?.pixels()[0])
    }

    /// The output in stops for an input in stops.
    fn output(curve: &ToneCurve, input: f32) -> Result<f32, Box<dyn Error>> {
        Ok(stops(apply(curve, [lightness(input), 0.0, 0.0])?[0]))
    }

    fn assert_close(found: f32, expected: f32, tolerance: f32) {
        let error = (found - expected).abs();
        assert!(error <= tolerance, "{found}, not {expected}");
    }

    /// The problems of these points, whether the curve may fall or not.
    fn problems(points: &[CurvePoint]) -> Vec<CurveError> {
        let points: Vec<_> = points.iter().copied().map(Some).collect();
        ToneCurve::problems(&points, false)
    }

    const DARK: [f32; 2] = [-10.0, -10.0];
    const BRIGHT: [f32; 2] = [3.0, 3.0];

    #[test]
    fn test_apply_changes_nothing_with_a_new_curve() -> Result<(), Box<dyn Error>> {
        let curve = ToneCurve::default();
        let valid = ToneCurve::new(1, curve.points().to_vec(), false, 1.0);
        assert_eq!(valid.as_ref(), Ok(&curve));
        assert_eq!(ToneCurve::VERSIONS.last(), Some(&curve.version()));
        for lightness in [-0.5, 0.0, 1e-30, 0.001, 0.05, 0.7, 1.0, 9.0] {
            let pixel = [lightness, 0.123, -0.321];
            assert_eq!(apply(&curve, pixel)?, pixel);
        }
        Ok(())
    }

    #[test]
    fn test_apply_changes_almost_nothing_with_a_nearly_straight_curve() -> Result<(), Box<dyn Error>>
    {
        // Close enough to a straight line to compare with it, but not taken for one.
        let points = vec![dark(-12.0, DARK), bright([3.0, 2.999_999], 4.0)];
        let curve = ToneCurve::new(1, points, false, 1.0)?;
        for lightness in [-0.5, 0.0, 1e-30, 0.001, 0.05, 0.7, 1.0, 9.0] {
            let pixel = [lightness, 0.123, -0.321];
            let changed = apply(&curve, pixel)?;
            for (found, expected) in changed.iter().zip(pixel) {
                assert_close(*found, expected, 1e-5 * lightness.abs().max(1.0));
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_continues_straight_beyond_the_ends() -> Result<(), Box<dyn Error>> {
        // A slope of 2 at the dark end and 0.5 at the bright one.
        let points = vec![dark(-10.0, [-11.0, -8.0]), bright([2.0, 2.0], 3.0)];
        let curve = ToneCurve::new(1, points, false, 1.0)?;
        for (input, expected) in [(-12.0, -10.0), (-14.0, -14.0), (4.0, 3.0), (10.0, 6.0)] {
            assert_close(output(&curve, input)?, expected, 1e-4);
        }
        // Vertical at both ends, which is limited to 4.
        let points = vec![dark(-10.0, [-12.0, -8.0]), bright([4.0, 0.0], 3.0)];
        let curve = ToneCurve::new(1, points, false, 1.0)?;
        for (input, expected) in [(-13.0, -14.0), (5.0, 7.0)] {
            assert_close(output(&curve, input)?, expected, 1e-4);
        }
        Ok(())
    }

    #[test]
    fn test_apply_stops_a_falling_dark_end_at_4_stops() -> Result<(), Box<dyn Error>> {
        // A slope of -1.
        let points = vec![dark(2.0, [-11.0, 1.0]), bright([3.0, -3.0], -3.0)];
        let curve = ToneCurve::new(1, points, true, 1.0)?;
        for (input, expected) in [(-13.0, 3.0), (-14.0, 4.0), (-20.0, 4.0), (-29.0, 4.0)] {
            assert_close(output(&curve, input)?, expected, 1e-4);
        }
        let brightest = lightness(4.0);
        assert_close(apply(&curve, [0.0; 3])?[0], brightest, 0.002);
        Ok(())
    }

    #[test]
    fn test_apply_multiplies_chroma_by_the_slope_of_plain_lightness() -> Result<(), Box<dyn Error>>
    {
        // Each line is halfway between its ends at -4 stops, and has the same slope everywhere.
        for (from, to, slope) in [
            (-12.0, 4.0, 1.0),
            (-12.0, 0.0, 0.75),
            (-8.0, -4.0, 0.25),
            (-6.0, -6.0, 0.0),
            (-2.0, -10.0, -0.5),
            (4.0, -12.0, -1.0),
        ] {
            let old = lightness(-4.0);
            let new = lightness((from + to) / 2.0);
            let plain_slope = slope * new / old;
            for (chroma, factor) in [
                (0.0, 1.0),
                (0.5, 0.5 + 0.5 * plain_slope),
                (1.0, plain_slope),
            ] {
                let changed = apply(&line(from, to, chroma)?, [old, 0.1, -0.2])?;
                assert_close(changed[0], new, 1e-5);
                assert_close(changed[1], 0.1 * factor, 1e-5);
                assert_close(changed[2], -0.2 * factor, 1e-5);
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_raises_chroma_where_contrast_is_raised() -> Result<(), Box<dyn Error>> {
        // Steep between -6 and -2 stops, where the slope is 2.
        let points = vec![
            dark(-12.0, [-10.0, -12.0]),
            point([-7.0, -10.0], [-6.0, -8.0], [-5.0, -6.0]),
            point([-3.0, -2.0], [-2.0, 0.0], [-1.0, 2.0]),
            bright([1.0, 4.0], 4.0),
        ];
        let old = lightness(-4.0);
        for (chroma, factor) in [(0.0, 1.0), (0.5, 1.5), (1.0, 2.0)] {
            let curve = ToneCurve::new(1, points.clone(), false, chroma)?;
            let changed = apply(&curve, [old, 0.1, -0.2])?;
            assert_close(changed[0], old, 1e-5);
            assert_close(changed[1], 0.1 * factor, 1e-5);
            assert_close(changed[2], -0.2 * factor, 1e-5);
        }
        Ok(())
    }

    #[test]
    fn test_apply_is_gradual_close_to_black() -> Result<(), Box<dyn Error>> {
        let falling = vec![dark(-3.0, [-11.0, -3.1]), bright([3.0, -5.0], -5.0)];
        for (curve, steepest) in [
            (ToneCurve::starting(0.72), 2.0),
            (ToneCurve::starting(1.72), 2.0),
            // Black lifted to -3 stops, by a flat and by an almost flat end.
            (line(-3.0, -3.0, 1.0)?, 1.0),
            (line(-3.0, 0.0, 1.0)?, 80.0),
            (ToneCurve::new(1, falling, true, 1.0)?, 80.0),
            (line(-11.0, 4.0, 1.0)?, 2.0),
        ] {
            // From lightness -0.1 to 0.2.
            let pixels = (-1000..2000).map(|step: i16| [f32::from(step) * 1e-4, 0.01, -0.02]);
            let image = Image::new(1, pixels.clone().collect()).ok_or("no image")?;
            let edited = curve.apply(image, &Workers::all())?;
            for ((before, after), old) in edited
                .pixels()
                .iter()
                .zip(&edited.pixels()[1..])
                .zip(pixels)
            {
                assert!(after.iter().all(|value| value.is_finite()));
                let change = (after[0] - before[0]).abs();
                assert!(change <= steepest * 1.01e-4, "{old:?}: {change}");
                let change = (after[1] - before[1]).abs();
                assert!(change < 0.01 * 0.02, "{old:?}: {change}");
                if old[0] < 0.03 {
                    assert_eq!(before[1..], old[1..], "only lightness changes");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_gives_finite_numbers_for_any_lightness() -> Result<(), Box<dyn Error>> {
        let steep = vec![dark(-12.0, [-12.0, 0.0]), bright([4.0, 0.0], 4.0)];
        let steep = ToneCurve::new(1, steep, false, 1.0)?;
        for curve in [&steep, &line(4.0, -12.0, 1.0)?, &ToneCurve::starting(0.72)] {
            for lightness in [-1e9, -1.0, -1e-40, 0.0, 1e-40, 1e-9, 1.0, 1e9] {
                let mut pixel = [lightness, 0.1, -0.1];
                for _ in 0..5 {
                    pixel = apply(curve, pixel)?;
                    assert!(
                        pixel.iter().all(|v| v.is_finite()),
                        "{lightness}: {pixel:?}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_new_checks_the_version_and_chroma() {
        let points = ToneCurve::default().points;
        let new = |version, chroma| ToneCurve::new(version, points.clone(), false, chroma);
        assert!(new(1, 0.0).is_ok());
        assert_eq!(new(2, 0.0), Err(EditError::UnknownVersion(2)));
        for chroma in [-0.01, 1.01, f32::NAN] {
            let result = new(1, chroma);
            assert!(matches!(result, Err(EditError::OutOfRange { .. })));
        }
    }

    #[test]
    fn test_new_keeps_the_points_as_given() -> Result<(), Box<dyn Error>> {
        let middle = CurvePoint {
            split: true,
            ..point([-5.123, -6.0], [-4.0, -4.0], [-4.0, 1.0])
        };
        let points = vec![dark(-12.0, DARK), middle, bright(BRIGHT, 4.0)];
        let curve = ToneCurve::new(1, points.clone(), true, 0.3)?;
        assert_eq!(curve.points(), points);
        assert!(curve.allow_falling());
        assert_eq!(curve.chroma(), 0.3);
        Ok(())
    }

    #[test]
    fn test_new_rejects_a_falling_curve_unless_allowed() -> Result<(), Box<dyn Error>> {
        // The ends rise, but the curve falls in between.
        let points = vec![dark(-6.0, [0.0, 4.0]), bright([-8.0, -12.0], -2.0)];
        let falls = EditError::BadCurve(CurveError::Falls(1));
        assert_eq!(ToneCurve::new(1, points.clone(), false, 1.0), Err(falls));
        assert!(ToneCurve::new(1, points, true, 1.0).is_ok());
        // Flat is not falling.
        assert!(!line(-6.0, -6.0, 1.0)?.allow_falling());
        Ok(())
    }

    #[test]
    fn test_new_rejects_a_curve_that_turns_back() {
        let middle = |right| CurvePoint {
            split: true,
            ..point([-5.0, -4.0], [-4.0, -4.0], right)
        };
        for (right, left) in [([4.0, 0.0], [-6.0, 0.0]), ([-4.5, -4.0], [3.0, 3.0])] {
            let points = vec![dark(-12.0, DARK), middle(right), bright(left, 4.0)];
            // Allowing it to fall makes no difference.
            for allow_falling in [false, true] {
                let result = ToneCurve::new(1, points.clone(), allow_falling, 1.0);
                let turns_back = EditError::BadCurve(CurveError::TurnsBack(2));
                assert_eq!(result, Err(turns_back));
            }
        }
    }

    #[test]
    fn test_problems_allows_handles_1_degree_out_of_line() {
        let degrees = |degrees: f32| {
            let (rise, run) = (45.0 + degrees).to_radians().sin_cos();
            let right = [-4.0 + run, -4.0 + rise];
            let points = [
                dark(-12.0, DARK),
                point([-5.0, -5.0], [-4.0, -4.0], right),
                bright(BRIGHT, 4.0),
            ];
            let mut split = points;
            split[1].split = true;
            assert_eq!(problems(&split), []);
            problems(&points)
        };
        for allowed in [0.0, 0.99, -0.99] {
            assert_eq!(degrees(allowed), [], "{allowed}");
        }
        for rejected in [1.01, -1.01, 30.0] {
            assert_eq!(degrees(rejected), [CurveError::OutOfLine(2)], "{rejected}");
        }
        // A handle at its point has no direction.
        let points = [
            dark(-12.0, DARK),
            point([-4.0, -4.0], [-4.0, -4.0], [-3.0, -4.0]),
            bright(BRIGHT, 4.0),
        ];
        assert_eq!(problems(&points), []);
    }

    #[test]
    fn test_can_reach_agrees_with_what_makes_a_curve() {
        // The handles of a curve with two points, all over the grid and a little beyond it.
        let values = [-13.0, -12.0, -11.0, -4.0, 1.5, 4.0, 4.1, f32::NAN];
        let places = values.map(|x| values.map(|y| [x, y]));
        let mut reached = 0;
        for right in places.as_flattened() {
            for left in places.as_flattened() {
                let points = [dark(-11.0, *right), bright(*left, 3.0)];
                for allow_falling in [false, true] {
                    let can_reach = points[0].can_reach(&points[1], allow_falling);
                    let curve = ToneCurve::new(1, points.to_vec(), allow_falling, 1.0);
                    assert_eq!(can_reach, curve.is_ok(), "{points:?}");
                    reached += usize::from(can_reach);
                }
            }
        }
        assert!(reached > 100, "{reached}");
        assert!(!dark(0.0, DARK).can_reach(&dark(0.0, DARK), true));
    }

    #[test]
    fn test_divided_keeps_the_shape() -> Result<(), Box<dyn Error>> {
        for (curve, at) in [
            (ToneCurve::starting(0.72), 1),
            (ToneCurve::starting(1.72), 0),
        ] {
            for share in [0.1, 0.5, 0.93] {
                let mut points = curve.points().to_vec();
                let divided = points[at].divided(&points[at + 1], share);
                let divided = divided.ok_or("no handles")?;
                assert!(divided.iter().all(CurvePoint::is_in_line));
                points.splice(at..at + 2, divided);
                let divided = ToneCurve::new(1, points, false, 1.0)?;
                for step in 0..160_u8 {
                    let input = -12.0 + f32::from(step) / 10.0;
                    assert_close(output(&divided, input)?, output(&curve, input)?, 1e-3);
                }
            }
        }
        let [first, _, last] = ToneCurve::default().points[0]
            .divided(&ToneCurve::default().points[1], 0.5)
            .ok_or("no handles")?;
        assert!(last.divided(&first, 0.5).is_none());
        Ok(())
    }

    #[test]
    fn test_problems_finds_all_of_them() {
        let first = CurvePoint {
            right: None,
            ..point([-12.0, -12.0], [-11.0, -12.0], [0.0; 2])
        };
        let second = CurvePoint {
            left: None,
            ..point([0.0; 2], [-4.0, 4.5], [-3.0, 4.0])
        };
        let last = point([-7.0, 4.0], [-5.0, 4.0], [-4.0, 4.0]);
        assert_eq!(
            problems(&[first, second, last]),
            [
                CurveError::FirstInput,
                CurveError::HandleBeforeFirst,
                CurveError::NoRightHandle(1),
                CurveError::OffGrid(2, 4.5),
                CurveError::NoLeftHandle(2),
                CurveError::OutOfOrder(2),
                CurveError::LastInput(3),
                CurveError::HandleAfterLast(3),
            ]
        );
        // The others are still checked when one could not be read.
        let unread = ToneCurve::problems(&[Some(first), None, Some(last)], false);
        assert_eq!(unread.len(), 5);
        assert_eq!(problems(&[]), [CurveError::PointCount(0)]);
        let middle = |at: u8| {
            let at = -11.0 + f32::from(at) / 2.0;
            point([at; 2], [at; 2], [at; 2])
        };
        let with = |count: u8| {
            let mut points = vec![dark(-12.0, [-12.0; 2])];
            points.extend((0..count).map(middle));
            points.push(bright([4.0; 2], 4.0));
            problems(&points)
        };
        assert_eq!(with(14), []);
        assert_eq!(with(15), [CurveError::PointCount(17)]);
    }
}
