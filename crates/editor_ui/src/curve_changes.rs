//! What a tone curve becomes when one of its points or handles changes. Whether a curve is allowed is always for
//! `editor_core` to say. Here, what the user asks for is brought as close to that as possible.
//!
//! A point that moves takes its handles along. They keep their direction, and become shorter where they would
//! not fit. No other point changes, except when one is added or removed beside it.
//!
//! Patent condition (ADR-0092, ADR-0142): a curve comes from what the user does, and never from the photo, its
//! histogram, the display or viewing conditions. Nothing here may get to know those.

use editor_core::setting::NumberSetting;
use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};

/// Dragging gives multiples of one in this many stops.
const PER_STOP: f32 = 100.0;

/// How close in input a point can be dragged to the next, in stops. Closer ones could hardly be told apart.
const CLOSEST: f32 = 0.1;

/// A handle shorter than this is put at its point, in stops. Rounding could turn it out of line.
const SHORTEST: f64 = 0.002;

/// How many lengths or directions are tried to find one that fits.
const TRIES: u8 = 32;

/// How often the range that holds the longest handle is halved.
const HALVINGS: u8 = 20;

/// A handle of a point, by where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Toward the point before.
    Left,
    /// Toward the point after.
    Right,
}

impl Side {
    /// Both.
    pub const BOTH: [Self; 2] = [Self::Left, Self::Right];

    /// The other one.
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// Where this handle of the point is, if it has one.
    pub fn of(self, point: &CurvePoint) -> Option<Position> {
        match self {
            Self::Left => point.left,
            Self::Right => point.right,
        }
    }

    fn set(self, point: &mut CurvePoint, handle: Position) {
        match self {
            Self::Left => point.left = Some(handle),
            Self::Right => point.right = Some(handle),
        }
    }
}

/// One of the two numbers of a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// The input.
    Input,
    /// The output.
    Output,
}

impl Axis {
    /// This number of the position.
    pub fn of(self, position: Position) -> f32 {
        match self {
            Self::Input => position.input,
            Self::Output => position.output,
        }
    }

    /// The position with this number changed.
    pub fn with(self, position: Position, value: f32) -> Position {
        match self {
            Self::Input => Position::new(value, position.output),
            Self::Output => Position::new(position.input, value),
        }
    }
}

/// A distance and direction on the grid, in stops.
type Offset = (f64, f64);

/// From one position to another.
fn offset(from: Position, to: Position) -> Offset {
    let change = |axis: Axis| f64::from(axis.of(to)) - f64::from(axis.of(from));
    (change(Axis::Input), change(Axis::Output))
}

fn length((run, rise): Offset) -> f64 {
    run.hypot(rise)
}

fn times((run, rise): Offset, factor: f64) -> Offset {
    (run * factor, rise * factor)
}

/// The position this far from another.
fn away(from: Position, (run, rise): Offset) -> Position {
    let sum = |from: f32, change: f64| {
        if change == 0.0 {
            return from;
        }
        let sum = f64::from(from) + change;
        // Adding numbers with two decimals gives one again, and not one that is a millionth off.
        let round = (sum * 100.0).round() / 100.0;
        (if (sum - round).abs() < 1.5e-6 {
            round
        } else {
            sum
        }) as f32
    };
    Position::new(sum(from.input, run), sum(from.output, rise))
}

/// The largest share of something, up to all of it, that fits. Where several ranges fit, it is in that of the largest.
fn largest(fits: impl Fn(f64) -> bool) -> Option<f64> {
    if fits(1.0) {
        return Some(1.0);
    }
    let share = |tried: u8| f64::from(tried) / f64::from(TRIES);
    let tried = (0..TRIES).rev().find(|tried| fits(share(*tried)))?;
    let (mut low, mut high) = (share(tried), share(tried + 1));
    for _ in 0..HALVINGS {
        let middle = (low + high) / 2.0;
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(low)
}

/// Goes from one position toward another as far as it fits, first along one axis and then along the other, so that what
/// is dragged against a limit slides along it. `from` must fit.
fn slide(from: Position, to: Position, fits: impl Fn(Position) -> bool) -> Position {
    let along = |from: Position, axis: Axis| {
        let (start, end) = (axis.of(from), axis.of(to));
        let hundredths = |value: f32| (value * PER_STOP).round() as i32;
        let (mut near, mut far) = (hundredths(start), hundredths(end));
        let first = near;
        let at = |step: i32| {
            let is_start = step == first;
            let value = if is_start {
                start
            } else {
                step as f32 / PER_STOP
            };
            axis.with(from, value)
        };
        if fits(at(far)) {
            return at(far);
        }
        // `near` fits and `far` does not.
        while near.abs_diff(far) > 1 {
            let middle = near + (far - near) / 2;
            if fits(at(middle)) {
                near = middle;
            } else {
                far = middle;
            }
        }
        at(near)
    };
    let (x, y) = (Axis::Input, Axis::Output);
    // How far it can go along one axis can depend on the other, so the first gets a second try.
    let ways = [[x, y, x], [y, x, y]].map(|axes| axes.into_iter().fold(from, along));
    let [one, other] = ways;
    if length(offset(one, to)) <= length(offset(other, to)) {
        one
    } else {
        other
    }
}

/// The points beside one, and whether the curve may fall. Together they say where that point and its handles fit.
struct Around<'a> {
    before: Option<&'a CurvePoint>,
    after: Option<&'a CurvePoint>,
    may_fall: bool,
}

impl<'a> Around<'a> {
    fn new(points: &'a [CurvePoint], at: usize, may_fall: bool) -> Self {
        Self {
            before: at.checked_sub(1).and_then(|before| points.get(before)),
            after: points.get(at + 1),
            may_fall,
        }
    }

    /// Whether the curve between this point and the one on this side is allowed.
    fn fits(&self, side: Side, point: &CurvePoint) -> bool {
        match side {
            Side::Left => (self.before).is_none_or(|before| before.can_reach(point, self.may_fall)),
            Side::Right => (self.after).is_none_or(|after| point.can_reach(after, self.may_fall)),
        }
    }

    /// The point with its handle on this side so far from it, or as much of that as fits.
    fn with_handle(&self, point: &CurvePoint, side: Side, full: Offset) -> Option<CurvePoint> {
        let with = |share: f64| {
            let offset = times(full, share);
            let is_tiny = length(offset) < SHORTEST;
            let handle = if is_tiny {
                point.at
            } else {
                away(point.at, offset)
            };
            let mut point = *point;
            side.set(&mut point, handle);
            point
        };
        largest(|share| self.fits(side, &with(share))).map(with)
    }

    /// The point with the other handle turned to be opposite the one on this side. It keeps its length as far as that
    /// fits.
    fn lined_up(&self, point: &CurvePoint, side: Side) -> Option<CurvePoint> {
        let (Some(kept), Some(turned)) = (side.of(point), side.other().of(point)) else {
            return Some(*point);
        };
        let opposite = offset(kept, point.at);
        if length(opposite) == 0.0 {
            return Some(*point);
        }
        let turned = length(offset(point.at, turned));
        self.with_handle(
            point,
            side.other(),
            times(opposite, turned / length(opposite)),
        )
    }

    /// The point, if its handles are in line or split, and otherwise with its shorter one turned.
    fn in_line(&self, point: &CurvePoint) -> Option<CurvePoint> {
        if point.split || point.is_in_line() {
            return Some(*point);
        }
        let length = |side: Side| {
            side.of(point)
                .map_or(0.0, |at| length(offset(point.at, at)))
        };
        let longer = if length(Side::Left) > length(Side::Right) {
            Side::Left
        } else {
            Side::Right
        };
        self.lined_up(point, longer)
    }

    /// The point at another place, with its handles.
    fn moved(&self, point: &CurvePoint, at: Position) -> Option<CurvePoint> {
        let mut moved = CurvePoint { at, ..*point };
        for side in Side::BOTH {
            if let Some(handle) = side.of(point) {
                moved = self.with_handle(&moved, side, offset(point.at, handle))?;
            }
        }
        self.in_line(&moved)
    }

    /// The point with one handle at this place, and the other in line with it unless they are split.
    fn with_handle_at(&self, point: &CurvePoint, side: Side, at: Position) -> Option<CurvePoint> {
        let is_tiny = length(offset(point.at, at)) < SHORTEST;
        let mut moved = *point;
        side.set(&mut moved, if is_tiny { point.at } else { at });
        if !self.fits(side, &moved) {
            return None;
        }
        if point.split {
            Some(moved)
        } else {
            self.lined_up(&moved, side)
        }
    }
}

/// The curve with these points instead, if that is allowed.
fn with_points(curve: &ToneCurve, points: Vec<CurvePoint>) -> Option<ToneCurve> {
    ToneCurve::new(
        curve.version(),
        points,
        curve.allow_falling(),
        curve.chroma(),
    )
    .ok()
}

/// The curve with one point changed to what this gives for it.
fn with_point(
    curve: &ToneCurve,
    at: usize,
    change: impl FnOnce(&Around<'_>, &CurvePoint) -> Option<CurvePoint>,
) -> Option<ToneCurve> {
    let around = Around::new(curve.points(), at, curve.allow_falling());
    let changed = change(&around, curve.points().get(at)?)?;
    let mut points = curve.points().to_vec();
    points[at] = changed;
    with_points(curve, points)
}

/// Whether this is a point between the two ends.
pub fn is_between(curve: &ToneCurve, point: usize) -> bool {
    (1..curve.points().len() - 1).contains(&point)
}

/// The curve with this point as close to `to` as it can be dragged. An end moves only up and down.
pub fn drag_point(curve: &ToneCurve, point: usize, to: Position) -> Option<ToneCurve> {
    with_point(curve, point, |around, start| {
        let input = match (around.before, around.after) {
            (Some(before), Some(after)) => {
                // Two that are closer already can stay so.
                let least = start.at.input.min(before.at.input + CLOSEST);
                let most = start.at.input.max(after.at.input - CLOSEST);
                to.input.clamp(least, most)
            }
            _ => start.at.input,
        };
        let to = Position::new(input, to.output);
        let at = slide(start.at, to, |at| around.moved(start, at).is_some());
        around.moved(start, at)
    })
}

/// The curve with this handle as close to `to` as it can be dragged. The other handle of the point turns with it,
/// unless they are split. `None` if the point has no such handle.
pub fn drag_handle(curve: &ToneCurve, point: usize, side: Side, to: Position) -> Option<ToneCurve> {
    with_point(curve, point, |around, start| {
        let from = side.of(start)?;
        let with = |at| around.with_handle_at(start, side, at);
        with(slide(from, to, |at| with(at).is_some())).or(Some(*start))
    })
}

/// The curve with one number of this point set to exactly this value. `None` if that is not allowed.
pub fn set_point(curve: &ToneCurve, point: usize, axis: Axis, value: f32) -> Option<ToneCurve> {
    with_point(curve, point, |around, start| {
        around.moved(start, axis.with(start.at, value))
    })
}

/// What one number of this point may be while the other stays. The input of an end can only be what it is.
pub fn allowed(curve: &ToneCurve, point: usize, axis: Axis) -> Option<NumberSetting> {
    let start = curve.points().get(point)?;
    let is_fixed = axis == Axis::Input && !is_between(curve, point);
    let around = Around::new(curve.points(), point, curve.allow_falling());
    let furthest = |value: f32| {
        if is_fixed {
            return axis.of(start.at);
        }
        let to = axis.with(start.at, value);
        axis.of(slide(start.at, to, |at| around.moved(start, at).is_some()))
    };
    let (min, max) = (furthest(ToneCurve::GRID.min), furthest(ToneCurve::GRID.max));
    // Two decimals are easier to read and type, and no further out. Whole hundredths stay as they are.
    let inward = (
        (min * PER_STOP - 0.01).ceil() / PER_STOP,
        (max * PER_STOP + 0.01).floor() / PER_STOP,
    );
    let (min, max) = if inward.0 <= inward.1 {
        inward
    } else {
        (min, max)
    };
    let default = axis.of(start.at);
    Some(NumberSetting { min, max, default })
}

/// The curve with another point on it, `share` of the way from this one to the next, and the place of the new
/// point. It keeps its shape. `None` if there are as many as there can be, or no room for one.
pub fn add_point(curve: &ToneCurve, after: usize, share: f64) -> Option<(ToneCurve, usize)> {
    let [point, next] = curve.points().get(after..after + 2)? else {
        return None;
    };
    let mut points = curve.points().to_vec();
    points.splice(after..after + 2, point.divided(next, share)?);
    let new = after + 1;
    // Rounding can leave any of the three a tiny bit outside of what is allowed.
    for at in [after, new + 1, new] {
        let around = Around::new(&points, at, curve.allow_falling());
        let fitted = around.moved(&points[at], points[at].at)?;
        points[at] = fitted;
    }
    Some((with_points(curve, points)?, new))
}

/// The curve without this point, which must not be an end. The handles that were on either side of it grow by as much
/// as adding a point there would shorten them, so a point that was added and not changed leaves no trace.
pub fn remove_point(curve: &ToneCurve, point: usize) -> Option<ToneCurve> {
    if !is_between(curve, point) {
        return None;
    }
    let [before, removed, after] = curve.points().get(point - 1..=point + 1)? else {
        return None;
    };
    let length = |side: Side| {
        let handle = side.of(removed).unwrap_or(removed.at);
        length(offset(removed.at, handle))
    };
    let (left, right) = (length(Side::Left), length(Side::Right));
    let share = if left + right > 0.0 {
        left / (left + right)
    } else {
        0.5
    };
    let share = share.clamp(0.05, 0.95);
    let grown = |point: &CurvePoint, side: Side, by: f64, fitting: f64| {
        let handle = side.of(point)?;
        let handle = away(point.at, times(offset(point.at, handle), fitting / by));
        let mut point = *point;
        side.set(&mut point, handle);
        Some(point)
    };
    let with = |fitting: f64| {
        let before = grown(before, Side::Right, share, fitting)?;
        let after = grown(after, Side::Left, 1.0 - share, fitting)?;
        let mut points = curve.points().to_vec();
        points.splice(point - 1..=point + 1, [before, after]);
        for at in [point - 1, point] {
            let around = Around::new(&points, at, curve.allow_falling());
            let fitted = around.in_line(&points[at])?;
            points[at] = fitted;
        }
        with_points(curve, points)
    };
    with(largest(|fitting| with(fitting).is_some())?)
}

/// The curve with the two handles of this point split, so that each can be dragged by itself. Nothing else changes.
pub fn split_handles(curve: &ToneCurve, point: usize) -> Option<ToneCurve> {
    with_point(curve, point, |_, point| {
        Some(CurvePoint {
            split: true,
            ..*point
        })
    })
}

/// The curve with the two handles of this point joined. If they are not in line, both turn to a direction between
/// theirs, and keep their lengths as far as that fits. `None` if there is none that fits.
pub fn join_handles(curve: &ToneCurve, point: usize) -> Option<ToneCurve> {
    with_point(curve, point, |around, start| {
        let joined = CurvePoint {
            split: false,
            ..*start
        };
        let (Some(left), Some(right)) = (joined.left, joined.right) else {
            return Some(joined);
        };
        if joined.is_in_line() {
            return Some(joined);
        }
        let (before, after) = (offset(left, joined.at), offset(joined.at, right));
        let (left, right) = (length(before), length(after));
        let turned = |share: f64| {
            let (one, other) = (
                times(before, (1.0 - share) / left),
                times(after, share / right),
            );
            let direction = (one.0 + other.0, one.1 + other.1);
            // Two that point the same way, straight up or down, have only a flat line between them.
            let direction = if length(direction) < 1e-6 {
                (1.0, 0.0)
            } else {
                times(direction, 1.0 / length(direction))
            };
            let point = around.with_handle(&joined, Side::Left, times(direction, -left))?;
            let point = around.with_handle(&point, Side::Right, times(direction, right))?;
            around.in_line(&point)
        };
        // From the middle outward.
        let halves = (0..=TRIES / 2).map(|tried| f64::from(tried) / f64::from(TRIES));
        let shares = halves.flat_map(|away| [0.5 - away, 0.5 + away]);
        shares.into_iter().find_map(turned)
    })
}

/// The curve with this option for falling. `None` if it falls now and could not any more.
pub fn allow_falling(curve: &ToneCurve, allowed: bool) -> Option<ToneCurve> {
    let points = curve.points().to_vec();
    ToneCurve::new(curve.version(), points, allowed, curve.chroma()).ok()
}

/// The curve with this chroma setting, if it may have that.
pub fn with_chroma(curve: &ToneCurve, chroma: f32) -> Option<ToneCurve> {
    let points = curve.points().to_vec();
    ToneCurve::new(curve.version(), points, curve.allow_falling(), chroma).ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;

    use editor_core::state::State;

    use super::*;
    use crate::editing::tests::curve_of;

    /// Made-up numbers that are the same in every run.
    pub(crate) struct Random(u64);

    impl Random {
        pub(crate) fn new(seed: u64) -> Self {
            Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
        }

        /// A whole number below this one.
        pub(crate) fn below(&mut self, end: usize) -> usize {
            // Xorshift.
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 20) as usize % end
        }

        /// A number in this range.
        pub(crate) fn between(&mut self, low: f32, high: f32) -> f32 {
            low + (high - low) * self.below(1 << 20) as f32 / (1 << 20) as f32
        }

        /// A position on the grid or a little beyond it, often exactly at its edge.
        fn position(&mut self) -> Position {
            let mut number = || match self.below(8) {
                0 => -12.0,
                1 => 4.0,
                _ => self.between(-14.0, 6.0),
            };
            Position::new(number(), number())
        }
    }

    /// A point with both handles, as (input, output).
    pub(crate) fn point(left: (f32, f32), at: (f32, f32), right: (f32, f32)) -> CurvePoint {
        let [left, at, right] = [left, at, right].map(|(x, y)| Position::new(x, y));
        CurvePoint {
            at,
            left: Some(left),
            right: Some(right),
            split: false,
        }
    }

    /// The starting curves, a straight line, and curves with unusual handles, which may fall or not.
    pub(crate) fn curves() -> Result<Vec<ToneCurve>, Box<dyn Error>> {
        let mut curves = vec![
            curve_of(&State::starting(0.72)).ok_or("no curve")?,
            curve_of(&State::starting(1.72)).ok_or("no curve")?,
            ToneCurve::default(),
        ];
        let first = |at, right| CurvePoint {
            left: None,
            ..point(at, at, right)
        };
        let last = |left, at| CurvePoint {
            right: None,
            ..point(left, at, at)
        };
        let corner = CurvePoint {
            split: true,
            ..point((-5.0, -6.0), (-4.0, -3.0), (-1.0, -3.0))
        };
        for points in [
            // Handles that reach past each other, and one at its point.
            vec![
                first((-12.0, -12.0), (-4.5, -6.0)),
                point((-10.0, -6.0), (-4.0, -4.0), (-4.0, -4.0)),
                last((-4.0, -4.0), (4.0, 4.0)),
            ],
            // Just within 1 degree of a straight line.
            vec![
                first((-12.0, -12.0), (-10.0, -12.0)),
                point((-5.0, -4.0), (-4.0, -4.0), (-3.0, -3.983)),
                last((3.0, 3.0), (4.0, 3.0)),
            ],
            vec![
                first((-12.0, -7.3333), (-11.0, -7.3333)),
                corner,
                last((4.0, 1.0), (4.0, 3.0)),
            ],
            // Flat, and as high as it can be.
            vec![
                first((-12.0, 4.0), (-7.0, 4.0)),
                last((-1.0, 4.0), (4.0, 4.0)),
            ],
        ] {
            curves.push(ToneCurve::new(1, points.clone(), false, 1.0)?);
            curves.push(ToneCurve::new(1, points, true, 0.3)?);
        }
        let falling = vec![
            first((-12.0, 3.0), (-10.0, 4.0)),
            point((-6.0, 2.0), (-4.0, -4.0), (-3.0, -7.0)),
            last((3.0, -12.0), (4.0, -5.0)),
        ];
        curves.push(ToneCurve::new(1, falling, true, 1.0)?);
        Ok(curves)
    }

    /// Checks what no change may ever break.
    pub(crate) fn check(curve: &ToneCurve) -> Result<(), Box<dyn Error>> {
        let (points, chroma) = (curve.points().to_vec(), curve.chroma());
        let again = ToneCurve::new(curve.version(), points, curve.allow_falling(), chroma)?;
        assert_eq!(again, *curve);
        // As it is after saving and opening a project, which writes the shortest text that gives a number.
        let read = |value: f32| value.to_string().parse::<f32>();
        for point in curve.points() {
            assert!(point.split || point.is_in_line(), "{point:?}");
            for at in [Some(point.at), point.left, point.right]
                .into_iter()
                .flatten()
            {
                assert_eq!((read(at.input)?, read(at.output)?), (at.input, at.output));
            }
        }
        Ok(())
    }

    fn at(input: f32, output: f32) -> Position {
        Position::new(input, output)
    }

    #[test]
    fn test_no_series_of_changes_makes_a_curve_that_is_rejected() -> Result<(), Box<dyn Error>> {
        let mut made = [0; 8];
        for (number, start) in curves()?.into_iter().enumerate() {
            for series in 0..150 {
                let mut random = Random::new((1000 * number + series) as u64);
                let mut curve = start.clone();
                for _ in 0..30 {
                    let count = curve.points().len();
                    let (point, to) = (random.below(count), random.position());
                    let side = Side::BOTH[random.below(2)];
                    let axis = [Axis::Input, Axis::Output][random.below(2)];
                    let kind = random.below(made.len());
                    let changed = match kind {
                        0 => {
                            let dragged = drag_point(&curve, point, to);
                            assert!(dragged.is_some(), "{curve:?}: {point} to {to:?}");
                            dragged
                        }
                        1 => {
                            let dragged = drag_handle(&curve, point, side, to);
                            let has_handle = side.of(&curve.points()[point]).is_some();
                            assert_eq!(dragged.is_some(), has_handle, "{curve:?}: {point}");
                            dragged
                        }
                        2 => {
                            let share = f64::from(random.between(0.001, 0.999));
                            let after = random.below(count - 1);
                            add_point(&curve, after, share).map(|(curve, _)| curve)
                        }
                        3 => {
                            let removed = remove_point(&curve, point);
                            assert_eq!(removed.is_some(), is_between(&curve, point), "{curve:?}");
                            removed
                        }
                        4 => split_handles(&curve, point),
                        5 => join_handles(&curve, point),
                        6 => set_point(&curve, point, axis, axis.of(to)),
                        _ => allow_falling(&curve, random.below(2) == 0),
                    };
                    if let Some(changed) = changed {
                        made[kind] += 1;
                        check(&changed)?;
                        curve = changed;
                    }
                }
            }
        }
        assert!(made.iter().all(|made| *made > 500), "{made:?}");
        Ok(())
    }

    #[test]
    fn test_dragging_back_to_the_start_gives_the_same_curve() -> Result<(), Box<dyn Error>> {
        for curve in curves()? {
            for (number, point) in curve.points().iter().enumerate() {
                assert_eq!(
                    drag_point(&curve, number, point.at).as_ref(),
                    Some(&curve),
                    "{number}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn test_drag_point_takes_its_handles_along_and_changes_no_other_point()
    -> Result<(), Box<dyn Error>> {
        let curve = &curves()?[0];
        let dragged = drag_point(curve, 1, at(-5.0, -5.0)).ok_or("not dragged")?;
        let expected = point((-7.9, -11.23), (-5.0, -5.0), (-3.25, -1.24));
        assert_eq!(dragged.points()[1], expected);
        for other in [0, 2, 3] {
            assert_eq!(dragged.points()[other], curve.points()[other]);
        }
        // An end keeps its input.
        let dragged = drag_point(curve, 3, at(1.0, 2.0)).ok_or("not dragged")?;
        assert_eq!(dragged.points()[3].at, at(4.0, 2.0));
        assert_eq!(dragged.points()[3].left, Some(at(3.0, 2.0)));
        Ok(())
    }

    #[test]
    fn test_drag_point_stops_and_slides_along_a_limit() -> Result<(), Box<dyn Error>> {
        let curve = &curves()?[0];
        // White is flat at an output of 0, so nothing before it can be higher.
        let up = drag_point(curve, 1, at(-4.5, 3.0)).ok_or("not dragged")?;
        assert_eq!(up.points()[1].at, at(-4.5, 0.0));
        let along = drag_point(curve, 1, at(-3.0, 3.0)).ok_or("not dragged")?;
        assert_eq!(along.points()[1].at, at(-3.0, 0.0));
        // Down at the grid's edge, its handles are shorter but still in line.
        let down = drag_point(curve, 1, at(-4.5, -11.9)).ok_or("not dragged")?;
        let down = down.points()[1];
        assert_eq!(down.at, at(-4.5, -11.9));
        assert!(
            down.left
                .is_some_and(|left| left.output >= -12.0 && left.input > -4.6)
        );
        // Never at the next point, whose handle is out of the way.
        let short = drag_handle(curve, 2, Side::Left, at(0.72, 0.0)).ok_or("not dragged")?;
        let close = drag_point(&short, 1, at(3.0, -0.5)).ok_or("not dragged")?;
        assert!((close.points()[1].at.input - 0.62).abs() < 1e-6);
        Ok(())
    }

    #[test]
    fn test_drag_handle_turns_the_other_unless_split() -> Result<(), Box<dyn Error>> {
        let curve = ToneCurve::default();
        let (curve, added) = add_point(&curve, 0, 0.5).ok_or("not added")?;
        assert_eq!(curve.points()[added].at, at(-4.0, -4.0));
        let start = curve.points()[added];
        let flat = drag_handle(&curve, added, Side::Right, at(-1.0, -4.0)).ok_or("not dragged")?;
        let turned = flat.points()[added];
        assert_eq!((turned.at, turned.right), (start.at, Some(at(-1.0, -4.0))));
        let left = turned.left.ok_or("no handle")?;
        assert_eq!(left.output, -4.0);
        let before = length(offset(start.at, start.left.ok_or("no handle")?));
        assert!((length(offset(turned.at, left)) - before).abs() < 1e-5);
        // Split, the other stays.
        let split = split_handles(&curve, added).ok_or("not split")?;
        let corner = drag_handle(&split, added, Side::Right, at(-1.0, -4.0)).ok_or("no")?;
        assert_eq!(corner.points()[added].left, start.left);
        assert_eq!(corner.points()[added].right, Some(at(-1.0, -4.0)));
        // Joined again, both have the direction between, and their lengths.
        let joined = join_handles(&corner, added).ok_or("not joined")?;
        let joined = joined.points()[added];
        assert!(!joined.split && joined.is_in_line());
        let (rise, run) = (22.5_f32.to_radians()).sin_cos();
        let right = joined.right.ok_or("no handle")?;
        assert!((right.input - (-4.0 + 3.0 * run)).abs() < 1e-5);
        assert!((right.output - (-4.0 + 3.0 * rise)).abs() < 1e-5);
        Ok(())
    }

    #[test]
    fn test_drag_handle_stops_before_the_curve_turns_back_or_falls() -> Result<(), Box<dyn Error>> {
        let (curve, added) = add_point(&ToneCurve::default(), 0, 0.5).ok_or("not added")?;
        let drag = |curve: &ToneCurve, to| {
            let dragged = drag_handle(curve, added, Side::Right, to)?;
            dragged.points()[added].right
        };
        assert_eq!(drag(&curve, at(-9.0, -2.0)), Some(at(-4.0, -2.0)));
        assert_eq!(drag(&curve, at(-2.0, -9.0)), Some(at(-2.0, -4.0)));
        let may_fall = allow_falling(&curve, true).ok_or("not allowed")?;
        assert_eq!(drag(&may_fall, at(-2.0, -9.0)), Some(at(-2.0, -9.0)));
        assert_eq!(drag(&may_fall, at(-2.0, -19.0)), Some(at(-2.0, -12.0)));
        Ok(())
    }

    #[test]
    fn test_remove_point_undoes_adding_it() -> Result<(), Box<dyn Error>> {
        for curve in curves()? {
            for after in 0..curve.points().len() - 1 {
                for share in [0.2, 0.5, 0.7] {
                    let (added, new) = add_point(&curve, after, share).ok_or("not added")?;
                    assert_eq!(new, after + 1);
                    let removed = remove_point(&added, new).ok_or("not removed")?;
                    let pairs = removed.points().iter().zip(curve.points());
                    for (found, expected) in pairs {
                        for side in Side::BOTH {
                            let (found, expected) = (side.of(found), side.of(expected));
                            assert_eq!(found.is_some(), expected.is_some());
                            let error = found.zip(expected).map(|(a, b)| length(offset(a, b)));
                            assert!(
                                error.is_none_or(|error| error < 0.01),
                                "{error:?}: {curve:?}"
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_add_point_stops_at_16() -> Result<(), Box<dyn Error>> {
        let mut curve = ToneCurve::default();
        while curve.points().len() < ToneCurve::MAX_POINTS {
            (curve, _) = add_point(&curve, curve.points().len() - 2, 0.3).ok_or("not added")?;
        }
        assert!(add_point(&curve, 0, 0.5).is_none());
        Ok(())
    }

    #[test]
    fn test_ends_cannot_be_removed() {
        let curve = ToneCurve::default();
        assert!(remove_point(&curve, 0).is_none() && remove_point(&curve, 1).is_none());
    }

    #[test]
    fn test_falling_cannot_be_forbidden_while_the_curve_falls() -> Result<(), Box<dyn Error>> {
        let falling = curves()?.pop().ok_or("no curve")?;
        assert!(allow_falling(&falling, false).is_none());
        let rising = drag_point(&falling, 0, at(-12.0, -12.0)).ok_or("not dragged")?;
        assert!(
            allow_falling(&rising, false).is_none(),
            "it still falls at its end"
        );
        let line = allow_falling(&ToneCurve::default(), true).ok_or("not allowed")?;
        assert_eq!(allow_falling(&line, false), Some(ToneCurve::default()));
        Ok(())
    }

    #[test]
    fn test_set_point_takes_exactly_what_is_allowed() -> Result<(), Box<dyn Error>> {
        for curve in curves()? {
            for number in 0..curve.points().len() {
                for axis in [Axis::Input, Axis::Output] {
                    let range = allowed(&curve, number, axis).ok_or("no range")?;
                    for value in [range.min, range.max] {
                        let set = set_point(&curve, number, axis, value).ok_or("not set")?;
                        assert_eq!(axis.of(set.points()[number].at), value);
                    }
                    for value in [range.min - 0.021, range.max + 0.021, f32::NAN] {
                        let set = set_point(&curve, number, axis, value);
                        assert!(set.is_none(), "{curve:?}: {number}, {axis:?}, {value}");
                    }
                }
            }
        }
        let curve = &curves()?[0];
        let set = set_point(curve, 1, Axis::Output, -5.1234).ok_or("not set")?;
        assert_eq!(set.points()[1].at, at(-4.5, -5.1234));
        Ok(())
    }
}
