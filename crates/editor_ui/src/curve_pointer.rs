//! Where a tone curve is on the screen, what the pointer is on, and what it makes of the curve. Nothing here draws, so
//! that all of it can be tested without a window.
//!
//! Places are in logical pixels to the right of and below the top left corner of the widget, which is a little larger
//! than the grid. So what is at the grid's edge can be seen and pressed in full.

use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};

use crate::curve_changes::{Side, add_point, drag_handle, drag_point};

/// How many logical pixels a stop is wide and high. With a whole number, the grid's lines are sharp.
pub const STOP: f32 = 17.0;

/// The width of the grid, which is as high.
pub const GRID: f32 = STOP * (ToneCurve::GRID.max - ToneCurve::GRID.min);

/// The space around it.
pub const MARGIN: f32 = 8.0;

/// The width and height of the widget.
pub const WIDGET: f32 = GRID + 2.0 * MARGIN;

/// How close the pointer must be to the middle of a point or a handle to take hold of it. This is much more than they
/// are drawn with, as on a dense screen a point is only a few millimeters large.
const REACH: f32 = 10.0;

/// How close it must be to the curve to add a point.
const CURVE_REACH: f32 = 7.0;

/// How far from its point a handle is drawn at least. One that is closer is drawn in its direction, but this far out,
/// so that both can be pressed.
const HANDLE_DISTANCE: f32 = 18.0;

/// How far the pointer must move before it drags anything, so that an unsteady click does not.
const DRAG_START: f32 = 3.0;

/// In how many parts the curve between two points is looked at and drawn.
pub const PARTS: u8 = 48;

/// A place on the screen.
pub type Place = (f32, f32);

/// Where a position on the curve's grid is.
pub fn place(at: Position) -> Place {
    (
        MARGIN + (at.input - ToneCurve::GRID.min) * STOP,
        MARGIN + (ToneCurve::GRID.max - at.output) * STOP,
    )
}

/// The position that is there, which can be beyond the grid.
fn position((x, y): Place) -> Position {
    Position::new(
        (x - MARGIN) / STOP + ToneCurve::GRID.min,
        ToneCurve::GRID.max - (y - MARGIN) / STOP,
    )
}

fn distance(one: Place, other: Place) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// Where a handle of the point is drawn and can be pressed. `None` if the point has no such handle.
pub fn handle_place(point: &CurvePoint, side: Side) -> Option<Place> {
    let middle = place(point.at);
    let real = place(side.of(point)?);
    if distance(middle, real) >= HANDLE_DISTANCE {
        return Some(real);
    }
    let toward = |to: Place, sign: f32| {
        let length = distance(middle, to);
        // Below that, rounding would decide the direction.
        let is_known = length > 0.01;
        is_known.then(|| {
            let part = |from: f32, to: f32| sign * (to - from) / length;
            (part(middle.0, to.0), part(middle.1, to.1))
        })
    };
    let opposite = side.other().of(point).filter(|_| !point.split);
    let direction = toward(real, 1.0)
        .or_else(|| toward(place(opposite?), -1.0))
        .unwrap_or(match side {
            Side::Left => (-1.0, 0.0),
            Side::Right => (1.0, 0.0),
        });
    let out = |from: f32, part: f32| (from + part * HANDLE_DISTANCE).clamp(0.0, WIDGET);
    Some((out(middle.0, direction.0), out(middle.1, direction.1)))
}

/// The curve as places close to each other, from left to right. Between two of them it is nearly straight.
pub fn outline(curve: &ToneCurve) -> Vec<Place> {
    let first = curve.points().first().map(|point| place(point.at));
    let pairs = curve.points().windows(2);
    let others = pairs.flat_map(|pair| {
        let share = |part: u8| f64::from(part) / f64::from(PARTS);
        let at = move |part| pair[0].divided(&pair[1], share(part));
        (1..=PARTS).filter_map(move |part| at(part).map(|[_, between, _]| place(between.at)))
    });
    first.into_iter().chain(others).collect()
}

/// What the pointer can take hold of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// This point.
    Point(usize),
    /// A handle of this point.
    Handle(usize, Side),
}

/// The point or handle that the pointer is on: the closest one within reach. The handles of a point can be pressed only
/// while it is selected. Of several at the same place, those of the selected point come first.
fn part_at(curve: &ToneCurve, selected: Option<usize>, at: Place) -> Option<Part> {
    let chosen = selected.and_then(|number| Some((number, curve.points().get(number)?)));
    let handles = chosen.into_iter().flat_map(|(number, point)| {
        Side::BOTH.into_iter().filter_map(move |side| {
            handle_place(point, side).map(|place| (Part::Handle(number, side), place))
        })
    });
    let others = curve.points().iter().enumerate();
    let others = others.filter(|(number, _)| Some(*number) != selected);
    let points = chosen.into_iter().chain(others);
    let points = points.map(|(number, point)| (Part::Point(number), place(point.at)));
    let parts = handles.chain(points);
    let near = parts.map(|(part, place)| (part, distance(place, at)));
    let near = near.filter(|(_, distance)| *distance <= REACH);
    // The first of those that are equally close.
    near.min_by(|one, other| one.1.total_cmp(&other.1))
        .map(|(part, _)| part)
}

/// The place on the curve that is closest to the pointer, if it is within reach: the point before it, and how far along
/// it is to the next one.
fn curve_at(curve: &ToneCurve, at: Place) -> Option<(usize, f64)> {
    let outline = outline(curve);
    let closest = outline.windows(2).enumerate().map(|(number, pair)| {
        let (run, rise) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        let length = run * run + rise * rise;
        let along = (at.0 - pair[0].0) * run + (at.1 - pair[0].1) * rise;
        let share = if length > 0.0 {
            (along / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let place = (pair[0].0 + share * run, pair[0].1 + share * rise);
        (number, share, distance(place, at))
    });
    let (number, share, distance) = closest.min_by(|one, other| one.2.total_cmp(&other.2))?;
    let parts = usize::from(PARTS);
    let share = ((number % parts) as f64 + f64::from(share)) / f64::from(PARTS);
    (distance <= CURVE_REACH).then_some((number / parts, share))
}

/// What pressing here would do, for the pointer's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Under {
    /// Take hold of a point or a handle.
    Part,
    /// Add a point.
    Curve,
    /// Neither.
    Nothing,
}

/// What the pointer is on.
pub fn under(curve: &ToneCurve, selected: Option<usize>, at: Place) -> Under {
    if part_at(curve, selected, at).is_some() {
        Under::Part
    } else if curve.points().len() < ToneCurve::MAX_POINTS && curve_at(curve, at).is_some() {
        Under::Curve
    } else {
        Under::Nothing
    }
}

/// A point or a handle that the pointer holds.
///
/// The curve is always worked out from how it was at the start, and not from the last movement. So it depends only on
/// where the pointer is, and going back gives the same curve again.
#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    /// The curve at the start, with the point if one was added.
    start: ToneCurve,
    part: Part,
    /// Where the part is drawn then.
    from: Place,
    /// Where the pointer was pressed.
    pressed: Place,
    /// Whether it has moved far enough for a drag.
    has_moved: bool,
}

impl Hold {
    /// The pointer is pressed here: on a handle of the selected point, on a point, or on the curve, which adds a point
    /// there. `None` if it is on none of them.
    pub fn new(curve: &ToneCurve, selected: Option<usize>, pressed: Place) -> Option<Self> {
        let (start, part) = match part_at(curve, selected, pressed) {
            Some(part) => (curve.clone(), part),
            None => {
                let (before, share) = curve_at(curve, pressed)?;
                let (curve, added) = add_point(curve, before, share)?;
                (curve, Part::Point(added))
            }
        };
        let from = match part {
            Part::Point(point) => place(start.points().get(point)?.at),
            Part::Handle(point, side) => handle_place(start.points().get(point)?, side)?,
        };
        Some(Self {
            start,
            part,
            from,
            pressed,
            has_moved: false,
        })
    }

    /// The point that is held, or whose handle is.
    pub fn point(&self) -> usize {
        match self.part {
            Part::Point(point) | Part::Handle(point, _) => point,
        }
    }

    /// The curve as it was when the pointer was pressed, with the point if one was added.
    pub fn start(&self) -> &ToneCurve {
        &self.start
    }

    /// The curve now that the pointer is here. `None` if it has not moved far enough to drag anything.
    pub fn moved_to(&mut self, at: Place) -> Option<ToneCurve> {
        self.has_moved |= distance(at, self.pressed) >= DRAG_START;
        if !self.has_moved {
            return None;
        }
        let (right, down) = (at.0 - self.pressed.0, at.1 - self.pressed.1);
        if (right, down) == (0.0, 0.0) {
            return Some(self.start.clone());
        }
        let to = position((self.from.0 + right, self.from.1 + down));
        match self.part {
            Part::Point(point) => {
                // What the pointer did not move keeps its exact number.
                let start = self.start.points().get(point)?.at;
                let moved = |by: f32, to: f32, start: f32| if by == 0.0 { start } else { to };
                let to = Position::new(
                    moved(right, to.input, start.input),
                    moved(down, to.output, start.output),
                );
                drag_point(&self.start, point, to)
            }
            Part::Handle(point, side) => drag_handle(&self.start, point, side, to),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::curve_changes::split_handles;
    use crate::curve_changes::tests::{Random, check, curves, point};

    #[test]
    fn test_no_series_of_drags_makes_a_curve_that_is_rejected() -> Result<(), Box<dyn Error>> {
        let (mut dragged, mut added) = (0, 0);
        for (number, start) in curves()?.into_iter().enumerate() {
            for series in 0..40 {
                let mut random = Random::new((1000 * number + series + 77) as u64);
                let mut curve = start.clone();
                let mut selected = None;
                for _ in 0..20 {
                    // Close to something most of the time.
                    let mut places = outline(&curve);
                    let chosen = selected.and_then(|at: usize| curve.points().get(at));
                    for side in Side::BOTH {
                        // Each counts as much as half of a segment.
                        let handle = chosen.and_then(|point| handle_place(point, side));
                        places.extend(handle.into_iter().cycle().take(24));
                    }
                    let near = places[random.below(places.len())];
                    let mut beside = |reach: f32| {
                        let (x, y) = (random.between(-reach, reach), random.between(-reach, reach));
                        (near.0 + x, near.1 + y)
                    };
                    let pressed = beside(8.0);
                    let Some(mut hold) = Hold::new(&curve, selected, pressed) else {
                        selected = None;
                        continue;
                    };
                    selected = Some(hold.point());
                    added += usize::from(hold.start().points().len() > curve.points().len());
                    check(hold.start())?;
                    let mut last = hold.start().clone();
                    for reach in [6.0, 40.0, 400.0, 20.0] {
                        if let Some(moved) = hold.moved_to(beside(reach)) {
                            check(&moved)?;
                            dragged += usize::from(moved != last);
                            last = moved;
                        }
                    }
                    if random.below(3) == 0 {
                        let back = hold.moved_to(pressed).ok_or("never moved")?;
                        assert_eq!(back, *hold.start());
                    }
                    curve = last;
                    if random.below(4) == 0 {
                        curve = split_handles(&curve, hold.point()).ok_or("not split")?;
                    }
                }
            }
        }
        assert!(dragged > 10_000 && added > 500, "{dragged}, {added}");
        Ok(())
    }

    #[test]
    fn test_pressing_a_point_or_handle_changes_no_number() -> Result<(), Box<dyn Error>> {
        for curve in curves()? {
            for (number, point) in curve.points().iter().enumerate() {
                let handles = Side::BOTH.map(|side| handle_place(point, side));
                let places = handles.into_iter().flatten().chain([place(point.at)]);
                for (x, y) in places {
                    let hold = Hold::new(&curve, Some(number), (x + 1.0, y - 1.0));
                    let mut hold = hold.ok_or("nothing there")?;
                    assert_eq!(hold.start(), &curve);
                    // An unsteady click.
                    assert!(hold.moved_to((x - 1.0, y)).is_none());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_every_point_and_handle_can_be_pressed_in_the_starting_curves()
    -> Result<(), Box<dyn Error>> {
        for curve in &curves()?[..3] {
            for (number, point) in curve.points().iter().enumerate() {
                let found = part_at(curve, None, place(point.at));
                assert_eq!(found, Some(Part::Point(number)));
                for side in Side::BOTH {
                    if let Some(place) = handle_place(point, side) {
                        let part = Part::Handle(number, side);
                        assert_eq!(part_at(curve, Some(number), place), Some(part));
                        assert_ne!(part_at(curve, None, place), Some(part));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_the_closest_of_two_points_is_taken_and_the_selected_of_two_equal_ones()
    -> Result<(), Box<dyn Error>> {
        let mut points = ToneCurve::default().points().to_vec();
        // 0.2 stops apart, which is 3.4 pixels, and with handles of no length.
        for at in [-4.2, -4.0] {
            points.insert(points.len() - 1, point((at, at), (at, at), (at, at)));
        }
        let curve = ToneCurve::new(1, points, false, 1.0)?;
        let (one, other) = (place(curve.points()[1].at), place(curve.points()[2].at));
        assert_eq!(
            part_at(&curve, None, (one.0 - 2.0, one.1)),
            Some(Part::Point(1))
        );
        assert_eq!(
            part_at(&curve, None, (other.0 + 2.0, other.1)),
            Some(Part::Point(2))
        );
        // Also if the other is selected, whose handles are out of the way.
        assert_eq!(part_at(&curve, Some(2), one), Some(Part::Point(1)));
        let middle = ((one.0 + other.0) / 2.0, (one.1 + other.1) / 2.0);
        for selected in [1, 2] {
            assert_eq!(
                part_at(&curve, Some(selected), middle),
                Some(Part::Point(selected))
            );
        }
        Ok(())
    }

    #[test]
    fn test_handle_at_its_point_is_drawn_beside_it_and_can_be_pulled_out()
    -> Result<(), Box<dyn Error>> {
        let mut points = ToneCurve::default().points().to_vec();
        points.insert(1, point((-5.0, -5.0), (-4.0, -4.0), (-4.0, -4.0)));
        let curve = ToneCurve::new(1, points, false, 1.0)?;
        let at = handle_place(&curve.points()[1], Side::Right).ok_or("no handle")?;
        let middle = place(Position::new(-4.0, -4.0));
        assert!((distance(at, middle) - HANDLE_DISTANCE).abs() < 1e-3);
        // In line with the other one.
        assert!((at.0 - middle.0 - (middle.1 - at.1)).abs() < 1e-3);
        let mut hold = Hold::new(&curve, Some(1), at).ok_or("nothing there")?;
        assert_eq!(hold.part, Part::Handle(1, Side::Right));
        let pulled = hold.moved_to((at.0 + 34.0, at.1)).ok_or("not moved")?;
        let handle = pulled.points()[1].right.ok_or("no handle")?;
        // It is now where the pointer is.
        assert!(
            distance(place(handle), (at.0 + 34.0, at.1)) < 0.2,
            "{handle:?}"
        );
        Ok(())
    }

    #[test]
    fn test_pressing_the_curve_adds_a_point_there_that_follows_the_pointer()
    -> Result<(), Box<dyn Error>> {
        let curve = &curves()?[0];
        let on_curve = outline(curve)[20];
        let pressed = (on_curve.0 - 2.0, on_curve.1 - 3.0);
        assert_eq!(under(curve, None, pressed), Under::Curve);
        let mut hold = Hold::new(curve, None, pressed).ok_or("nothing there")?;
        assert_eq!((hold.point(), hold.start().points().len()), (1, 5));
        let added = place(hold.start().points()[1].at);
        assert!(distance(added, on_curve) < 4.0);
        let moved = hold
            .moved_to((pressed.0, pressed.1 - 34.0))
            .ok_or("not moved")?;
        let now = place(moved.points()[1].at);
        assert_eq!(now.0, added.0);
        assert!((added.1 - 34.0 - now.1).abs() < 0.1);
        // Nothing is added away from the curve, or when there are 16 already.
        let away = (on_curve.0, on_curve.1 - 60.0);
        assert!(Hold::new(curve, None, away).is_none());
        assert_eq!(under(curve, None, away), Under::Nothing);
        let mut full = ToneCurve::default();
        while full.points().len() < ToneCurve::MAX_POINTS {
            (full, _) = add_point(&full, full.points().len() - 2, 0.1).ok_or("not added")?;
        }
        let free = outline(&full)[outline(&full).len() - 20];
        assert_eq!(under(&full, None, free), Under::Nothing);
        assert!(Hold::new(&full, None, free).is_none());
        Ok(())
    }

    #[test]
    fn test_place_and_position_are_opposites() {
        for at in [(-12.0, 4.0), (0.0, 0.0), (4.0, -12.0), (-3.3, 1.7)] {
            let found = position(place(Position::new(at.0, at.1)));
            assert!((found.input - at.0).abs() < 1e-5 && (found.output - at.1).abs() < 1e-5);
        }
        assert_eq!(place(Position::new(-12.0, 4.0)), (MARGIN, MARGIN));
        assert_eq!(
            place(Position::new(4.0, -12.0)),
            (MARGIN + GRID, MARGIN + GRID)
        );
    }
}
