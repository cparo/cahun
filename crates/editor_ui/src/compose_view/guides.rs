//! The guides: lines inside the frame that help to place it. They follow the frame, whatever happens to that.
//!
//! [`Turns`] gives the golden spiral, as plain geometry that knows nothing of a screen. It is built of boxes. Each cuts the larger part
//! of the golden ratio off what the ones before left, and holds a quarter of a turn.

use editor_core::compose::{Direction, Guide, Quadrant, Spiral};

use super::{Drawing, RED};
use crate::shapes::Shape;

/// The larger part of a length that is divided in the golden ratio: 61.8%.
const LARGER: f64 = 0.618_033_988_749_894_9;

/// Two opposite corners: the left upper and the right lower one.
type Rectangle = [[f64; 2]; 2];

/// A quarter of a turn of a spiral, given by two opposite corners of the box that it fills.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turn {
    /// The one around which the curve goes.
    middle: [f64; 2],
    /// The one that it goes away from, and toward again.
    corner: [f64; 2],
}

/// The quarter turns of a golden spiral from the largest inward, without an end.
struct Turns {
    /// What the boxes so far have left.
    rest: Rectangle,
    /// How many there were.
    count: usize,
    /// The axis that the first box is cut off along: 0 for across, and 1 for down. The others take turns.
    first: usize,
    /// Whether the spiral's center lies to the right, and whether it lies below the middle.
    is_far: [bool; 2],
}

/// The golden spiral with these options in a frame between these two corners.
fn turns(spiral: Spiral, frame: Rectangle) -> Turns {
    let is_far = match spiral.quadrant {
        Quadrant::UpperLeft => [false, false],
        Quadrant::UpperRight => [true, false],
        Quadrant::LowerLeft => [false, true],
        Quadrant::LowerRight => [true, true],
    };
    // Only one way around leads to each quadrant from a box at the left or the right, and only the other from one at the top or the
    // bottom.
    let is_clockwise = spiral.direction == Direction::Clockwise;
    let is_lying = is_clockwise == (is_far[0] == is_far[1]);
    let first = usize::from(!is_lying);
    let rest = if spiral.stretched {
        frame
    } else {
        golden_rectangle(frame, first, is_far)
    };
    Turns {
        rest,
        count: 0,
        first,
        is_far,
    }
}

/// The largest golden rectangle whose own golden lines cross where those of the frame do, in the quadrant that `is_far` says. Its
/// longer side is along the axis `long`.
///
/// The fifth box of a golden spiral touches that crossing. Lines at the same share of both make a rectangle of any size that is no
/// larger than the frame lie inside it.
fn golden_rectangle([from, to]: Rectangle, long: usize, is_far: [bool; 2]) -> Rectangle {
    let sides = [to[0] - from[0], to[1] - from[1]];
    let length = sides[long].min(sides[1 - long] / LARGER);
    let mut own = [length * LARGER; 2];
    own[long] = length;
    let start = [0, 1].map(|axis| {
        let share = if is_far[axis] { LARGER } else { 1.0 - LARGER };
        from[axis] + share * (sides[axis] - own[axis])
    });
    [start, [start[0] + own[0], start[1] + own[1]]]
}

impl Iterator for Turns {
    type Item = Turn;

    fn next(&mut self) -> Option<Turn> {
        let [from, to] = self.rest;
        // Each box is cut off at the side that follows the last one around: first away from the center, and two later opposite that.
        let is_at_start = |count: usize| {
            let axis = (self.first + count) % 2;
            self.is_far[axis] == (count % 4 < 2)
        };
        let (axis, other) = (
            (self.first + self.count) % 2,
            (self.first + self.count + 1) % 2,
        );
        let part = LARGER * (to[axis] - from[axis]);
        let (mut middle, mut corner) = ([0.0; 2], [0.0; 2]);
        if is_at_start(self.count) {
            let cut = from[axis] + part;
            self.rest[0][axis] = cut;
            (middle[axis], corner[axis]) = (cut, from[axis]);
        } else {
            let cut = to[axis] - part;
            self.rest[1][axis] = cut;
            (middle[axis], corner[axis]) = (cut, to[axis]);
        }
        // The curve goes on into the next box, and so turns toward its side.
        (middle[other], corner[other]) = if is_at_start(self.count + 1) {
            (to[other], from[other])
        } else {
            (from[other], to[other])
        };
        self.count = (self.count + 1) % 4;
        Some(Turn { middle, corner })
    }
}

impl Drawing {
    /// This guide in this frame. All of it lies inside.
    pub(super) fn guide(&self, frame: [(f32, f32); 2], guide: Guide) -> Vec<Shape> {
        let thick = self.pixels(1.0);
        let [(left, top), (right, bottom)] = frame;
        // Lines that are not level or upright are smoothed by half a pixel. Their middle stays this far inside.
        let inset = thick / 2.0 + 0.5;
        let inner = [(left + inset, top + inset), (right - inset, bottom - inset)];
        if inner[0].0 >= inner[1].0 || inner[0].1 >= inner[1].1 {
            // There is no room for a line in so small a frame.
            return Vec::new();
        }
        match guide {
            Guide::None => Vec::new(),
            Guide::CenterLines => self.lines_at(frame, &[0.5]),
            Guide::Thirds => self.lines_at(frame, &[1.0 / 3.0, 2.0 / 3.0]),
            Guide::GoldenRatio(spiral) => {
                let lines = self.lines_at(frame, &[1.0 - LARGER, LARGER]);
                let spiral = spiral.map(|spiral| self.spiral(inner, spiral));
                lines
                    .into_iter()
                    .chain(spiral.unwrap_or_default())
                    .collect()
            }
            Guide::Diagonals => {
                let [(left, top), (right, bottom)] = inner;
                let ends = [
                    ((left, top), (right, bottom)),
                    ((left, bottom), (right, top)),
                ];
                let half = thick / self.scale / 2.0;
                let line =
                    |(from, to)| Shape::line(self.logical(from), self.logical(to), half, RED);
                ends.map(line).into()
            }
        }
    }

    /// Lines across and down through the frame at these shares of its height and width.
    fn lines_at(
        &self,
        [(left, top), (right, bottom)]: [(f32, f32); 2],
        shares: &[f64],
    ) -> Vec<Shape> {
        let thick = self.pixels(1.0);
        let at = |from: f32, to: f32, share: f64| self.start(from + share as f32 * (to - from));
        let columns = shares.iter().map(|share| at(left, right, *share));
        let columns = columns.map(|x| self.rectangle((x, top), (x + thick, bottom), RED));
        let rows = shares.iter().map(|share| at(top, bottom, *share));
        let rows = rows.map(|y| self.rectangle((left, y), (right, y + thick), RED));
        columns.chain(rows).flatten().collect()
    }

    /// The golden spiral with these options in this frame, as far inward as its turns are wider than the line.
    fn spiral(&self, frame: [(f32, f32); 2], spiral: Spiral) -> Vec<Shape> {
        let thick = self.pixels(1.0);
        let least = f64::from(3.0 * thick);
        let frame = frame.map(|(x, y)| [f64::from(x), f64::from(y)]);
        let is_wide_enough = |Turn { middle, corner }: &Turn| {
            (0..2).all(|axis| (corner[axis] - middle[axis]).abs() >= least)
        };
        let place = |[x, y]: [f64; 2]| self.logical((x as f32, y as f32));
        let half = thick / self.scale / 2.0;
        let turns = turns(spiral, frame).take_while(is_wide_enough);
        let quarters =
            turns.map(|turn| Shape::quarter(place(turn.middle), place(turn.corner), half, RED));
        quarters.collect()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::super::tests::{drawn, part, screen, view};
    use super::super::{ComposeView, Screen};
    use super::*;
    use crate::screen::{Screen as Window, WINDOW, skipped};

    const QUADRANTS: [Quadrant; 4] = [
        Quadrant::UpperLeft,
        Quadrant::UpperRight,
        Quadrant::LowerLeft,
        Quadrant::LowerRight,
    ];

    /// Every spiral there is.
    fn spirals() -> Vec<Spiral> {
        let mut spirals = Vec::new();
        for quadrant in QUADRANTS {
            for direction in [Direction::Clockwise, Direction::Counterclockwise] {
                for stretched in [true, false] {
                    spirals.push(Spiral {
                        quadrant,
                        direction,
                        stretched,
                    });
                }
            }
        }
        spirals
    }

    /// Frames that lie, stand and are square, one that is golden, and the narrowest there can be.
    const SIZES: [[f64; 2]; 9] = [
        [600.0, 400.0],
        [400.0, 600.0],
        [500.0, 500.0],
        [1600.0, 900.0],
        [900.0, 1600.0],
        [1_618.033_988_749_895, 1000.0],
        [1000.0, 1_618.033_988_749_895],
        [5000.0, 50.0],
        [50.0, 5000.0],
    ];

    /// The place of every frame's left upper corner.
    const START: [f64; 2] = [30.0, -70.0];

    fn is_close(one: [f64; 2], other: [f64; 2]) -> bool {
        (one[0] - other[0]).hypot(one[1] - other[1]) < 1e-6
    }

    /// The left upper and the right lower corner of the box of this turn.
    fn box_of(Turn { middle, corner }: Turn) -> Rectangle {
        let pair = |choose: fn(f64, f64) -> f64| [0, 1].map(|at| choose(middle[at], corner[at]));
        [pair(f64::min), pair(f64::max)]
    }

    /// Where this turn starts and ends, if the one after it is `next`.
    fn ends(turn: Turn, next: Turn) -> Result<[[f64; 2]; 2], Box<dyn Error>> {
        let ends = |turn: Turn| {
            let Turn { middle, corner } = turn;
            [[middle[0], corner[1]], [corner[0], middle[1]]]
        };
        let [one, other] = ends(turn);
        let goes_on = |end| ends(next).iter().any(|start| is_close(*start, end));
        match (goes_on(one), goes_on(other)) {
            (true, false) => Ok([other, one]),
            (false, true) => Ok([one, other]),
            both => Err(format!("{turn:?} and {next:?}: {both:?}").into()),
        }
    }

    #[test]
    fn test_turns_place_the_fifth_box_at_the_crossing_of_the_golden_lines() {
        for size in SIZES {
            let end = [START[0] + size[0], START[1] + size[1]];
            for spiral in spirals() {
                let words = format!("{spiral:?} in {size:?}");
                let (x, y) = match spiral.quadrant {
                    Quadrant::UpperLeft => (0.381_966_011_25, 0.381_966_011_25),
                    Quadrant::UpperRight => (0.618_033_988_75, 0.381_966_011_25),
                    Quadrant::LowerLeft => (0.381_966_011_25, 0.618_033_988_75),
                    Quadrant::LowerRight => (0.618_033_988_75, 0.618_033_988_75),
                };
                let crossing = [START[0] + x * size[0], START[1] + y * size[1]];
                let boxes: Vec<Rectangle> =
                    turns(spiral, [START, end]).take(12).map(box_of).collect();
                let [from, to] = boxes[4];
                let corners = [from, to, [from[0], to[1]], [to[0], from[1]]];
                assert!(corners.iter().any(|at| is_close(*at, crossing)), "{words}");
                // All of it is further out than both lines.
                for axis in [0, 1] {
                    let is_outer = if [x, y][axis] > 0.5 {
                        from[axis] >= crossing[axis] - 1e-6
                    } else {
                        to[axis] <= crossing[axis] + 1e-6
                    };
                    assert!(is_outer, "{words}");
                }
                // No box is outside the frame, and each is smaller than the one before.
                let mut last = f64::INFINITY;
                for [from, to] in &boxes {
                    let is_inside = |axis: usize| {
                        from[axis] >= START[axis] - 1e-6 && to[axis] <= end[axis] + 1e-6
                    };
                    assert!(is_inside(0) && is_inside(1), "{words}");
                    let area = (to[0] - from[0]) * (to[1] - from[1]);
                    assert!(area < last, "{words}");
                    last = area;
                }
            }
        }
    }

    #[test]
    fn test_turns_wind_as_asked_without_a_corner_toward_their_quadrant()
    -> Result<(), Box<dyn Error>> {
        for size in SIZES {
            let frame = [START, [START[0] + size[0], START[1] + size[1]]];
            for spiral in spirals() {
                let words = format!("{spiral:?} in {size:?}");
                let found: Vec<Turn> = turns(spiral, frame).take(25).collect();
                for pair in found.windows(2) {
                    let (turn, next) = (pair[0], pair[1]);
                    let [start, end] = ends(turn, next)?;
                    // Both go around their middles in the same direction where they meet, so there is no corner.
                    let (one, other) = (turn.middle, next.middle);
                    let is_straight = |axis: usize| {
                        (one[axis] - end[axis]).abs() < 1e-6
                            && (other[axis] - end[axis]).abs() < 1e-6
                    };
                    assert!(is_straight(0) || is_straight(1), "{words}");
                    let [x, y] = [start[0] - one[0], start[1] - one[1]];
                    let [to_x, to_y] = [end[0] - one[0], end[1] - one[1]];
                    // Down counts as more.
                    let is_clockwise = x * to_y - y * to_x > 0.0;
                    assert_eq!(
                        is_clockwise,
                        spiral.direction == Direction::Clockwise,
                        "{words}"
                    );
                }
                let center = found.last().ok_or("no turn")?.middle;
                let is_right = center[0] > START[0] + size[0] / 2.0;
                let is_lower = center[1] > START[1] + size[1] / 2.0;
                let expected = match (is_right, is_lower) {
                    (false, false) => Quadrant::UpperLeft,
                    (true, false) => Quadrant::UpperRight,
                    (false, true) => Quadrant::LowerLeft,
                    (true, true) => Quadrant::LowerRight,
                };
                assert_eq!(spiral.quadrant, expected, "{words}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_turns_fill_the_frame_or_keep_their_proportions() {
        for size in SIZES {
            let frame = [START, [START[0] + size[0], START[1] + size[1]]];
            for spiral in spirals() {
                let words = format!("{spiral:?} in {size:?}");
                let boxes: Vec<Rectangle> = turns(spiral, frame).take(25).map(box_of).collect();
                let least = |axis: usize| {
                    boxes
                        .iter()
                        .map(|[from, _]| from[axis])
                        .fold(f64::INFINITY, f64::min)
                };
                let most = |axis: usize| {
                    boxes
                        .iter()
                        .map(|[_, to]| to[axis])
                        .fold(f64::NEG_INFINITY, f64::max)
                };
                let [width, height] = [0, 1].map(|axis| most(axis) - least(axis));
                let (fills_width, fills_height) = (
                    (width - size[0]).abs() < 1e-3,
                    (height - size[1]).abs() < 1e-3,
                );
                if spiral.stretched {
                    assert!(fills_width && fills_height, "{words}");
                    continue;
                }
                // It is as large as fits, in a golden rectangle that is made of squares.
                assert!(fills_width || fills_height, "{words}");
                let stretch = width.max(height) / width.min(height);
                assert!((stretch - 1.618_033_988_75).abs() < 1e-3, "{words}");
                for [from, to] in &boxes {
                    let sides = [to[0] - from[0], to[1] - from[1]];
                    assert!((sides[0] - sides[1]).abs() < 1e-6, "{words}");
                }
            }
        }
    }

    /// Draws this frame with the guide and without, and gives the pixels that the guide changes.
    fn changed(
        window: &mut Window<crate::shapes::Shapes>,
        view: &ComposeView,
        screen: &Screen,
    ) -> Result<Vec<Option<[u8; 4]>>, Box<dyn Error>> {
        let without = ComposeView {
            guide: Guide::None,
            ..*view
        };
        let without = drawn(window, &without, screen)?;
        let with = drawn(window, view, screen)?;
        let pairs = with.into_iter().zip(without);
        Ok(pairs
            .map(|(with, without)| (with != without).then_some(with))
            .collect())
    }

    /// Frames in the picture of `screen`, with their first and last pixels on the screen, from the left and from the top.
    fn frames() -> [(ComposeView, [usize; 4]); 3] {
        [
            (view(part(500, 250, 1000, 500)), [150, 350, 150, 250]),
            (view(part(750, 0, 500, 1000)), [200, 300, 100, 300]),
            (view(part(500, 0, 1000, 1000)), [150, 350, 100, 300]),
        ]
    }

    #[test]
    fn test_lines_are_at_their_share_of_every_frame() -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        for (guide, shares) in [
            (Guide::None, vec![]),
            (Guide::CenterLines, vec![0.5]),
            (Guide::Thirds, vec![1.0 / 3.0, 2.0 / 3.0]),
            (Guide::GoldenRatio(None), vec![0.382, 0.618]),
        ] {
            for (mut view, [left, right, top, bottom]) in frames() {
                view.guide = guide;
                for (scale, thick) in [(1.0, 1), (2.0, 2)] {
                    let pixels = changed(&mut window, &view, &screen(scale))?;
                    // Near the corner of the frame, only the upright or only the level lines are crossed.
                    let columns: Vec<usize> = (0..WINDOW)
                        .filter(|x| pixels[(top + 30) * WINDOW + x].is_some())
                        .collect();
                    let rows: Vec<usize> = (0..WINDOW)
                        .filter(|y| pixels[y * WINDOW + left + 30].is_some())
                        .collect();
                    for (found, (from, to)) in [(columns, (left, right)), (rows, (top, bottom))] {
                        let middle = |share: f64| from as f64 + share * (to - from) as f64;
                        assert_eq!(found.len(), thick * shares.len(), "{guide:?}: {found:?}");
                        for (line, share) in found.chunks(thick).zip(&shares) {
                            let at = line[0] as f64 + thick as f64 / 2.0;
                            assert!((at - middle(*share)).abs() <= 0.6, "{guide:?}: {found:?}");
                        }
                    }
                    // The edges and marks of the frame lie over the ends of the lines.
                    let inside: Vec<[u8; 4]> = (top + 10..bottom - 10)
                        .flat_map(|y| &pixels[y * WINDOW + left + 10..y * WINDOW + right - 10])
                        .filter_map(|pixel| *pixel)
                        .collect();
                    assert!(
                        inside.iter().all(|pixel| *pixel == [255, 0, 0, 255]),
                        "{guide:?}"
                    );
                }
            }
        }
        Ok(())
    }

    /// Every guide that has curves or lines aslant.
    fn smooth_guides() -> Vec<Guide> {
        let spirals = spirals().into_iter();
        let spirals = spirals.map(|spiral| Guide::GoldenRatio(Some(spiral)));
        spirals.chain([Guide::Diagonals]).collect()
    }

    #[test]
    fn test_no_guide_leaves_the_frame_and_all_are_pure_red() -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        for guide in smooth_guides() {
            for (mut view, [left, right, top, bottom]) in frames() {
                view.guide = guide;
                for scale in [1.0, 2.0] {
                    let pixels = changed(&mut window, &view, &screen(scale))?;
                    for (at, pixel) in pixels.iter().enumerate() {
                        let Some(pixel) = pixel else { continue };
                        let (x, y) = (at % WINDOW, at / WINDOW);
                        let is_inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                        assert!(is_inside, "{guide:?}: {x}, {y}");
                        // The frame's dark edge lies over its ends.
                        let inside = 4..WINDOW;
                        if inside.contains(&(x - left)) && inside.contains(&(y - top)) {
                            assert_eq!((pixel[1], pixel[2]), (0, 0), "{guide:?}: {x}, {y}");
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_spiral_is_one_thin_line_at_every_size() -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        // Once in a small frame, and once in a large one, with the center of a stretched spiral at the lower right in view.
        let small = (150.0, 120.0, 450.0, 350.0);
        let large = (-30_000.0, -20_000.0, 11_805.0, 7_985.0);
        let mut checked = [0; 2];
        for (number, (left, top, right, bottom)) in [small, large].into_iter().enumerate() {
            for spiral in spirals() {
                for (scale, thick) in [(1.0_f32, 1.0), (2.0, 2.0)] {
                    let drawing = Drawing {
                        room: (WINDOW as u32, WINDOW as u32),
                        corner: (0.0, 0.0),
                        scale,
                    };
                    let shapes = drawing.spiral([(left, top), (right, bottom)], spiral);
                    assert!(shapes.len() < 30);
                    let whole = iced::Rectangle {
                        x: 0.0,
                        y: 0.0,
                        width: WINDOW as f32 / scale,
                        height: WINDOW as f32 / scale,
                    };
                    let shown = crate::shapes::Shapes(shapes.clone());
                    let pixels = window.draw(&shown, whole, scale)?;
                    for (place, shape) in shapes.iter().enumerate() {
                        let of = |(x, y): (f32, f32)| (x * scale, y * scale);
                        let (middle, corner) = (of(shape.from), of(shape.to));
                        let radii = (corner.0 - middle.0, corner.1 - middle.1);
                        // Around smaller turns, the next one is as close as the line is wide.
                        if radii.0.abs().min(radii.1.abs()) < 20.0 {
                            continue;
                        }
                        for step in 0..=2000 {
                            let (sin, cos) =
                                (step as f32 / 2000.0 * std::f32::consts::FRAC_PI_2).sin_cos();
                            let at = (middle.0 + radii.0 * cos, middle.1 + radii.1 * sin);
                            // The very start of the spiral has no neighbour. Its other end is checked with the next turn.
                            let is_end = (radii.0 * cos).abs().min((radii.1 * sin).abs()) < 1.0;
                            if place == 0 && is_end {
                                continue;
                            }
                            let seen = 4.0..WINDOW as f32 - 4.0;
                            if !seen.contains(&at.0) || !seen.contains(&at.1) {
                                continue;
                            }
                            // All that the line covers of the pixels straight across it, in the direction closer to that.
                            let slope = (cos / radii.0, sin / radii.1);
                            let is_flat = slope.1.abs() > slope.0.abs();
                            let covered: f32 = (-3..=3)
                                .map(|away| {
                                    let (x, y) = (at.0 as i32, at.1 as i32);
                                    let (x, y) = if is_flat {
                                        (x, y + away)
                                    } else {
                                        (x + away, y)
                                    };
                                    f32::from(pixels[y as usize * WINDOW + x as usize][3]) / 255.0
                                })
                                .sum();
                            let length = slope.0.hypot(slope.1);
                            let across = slope.0.abs().max(slope.1.abs()) / length;
                            let expected = thick / across;
                            assert!(
                                (covered - expected).abs() < 0.45,
                                "{spiral:?} at {at:?}: {covered} in place of {expected}"
                            );
                            checked[number] += 1;
                        }
                    }
                }
            }
        }
        assert!(checked.iter().all(|count| *count > 500), "{checked:?}");
        Ok(())
    }

    #[test]
    fn test_guide_survives_a_frame_of_any_size() {
        let drawing = Drawing {
            room: (1000, 800),
            corner: (0.0, 0.0),
            scale: 1.0,
        };
        let guides = smooth_guides().into_iter().chain([Guide::Thirds]);
        for guide in guides {
            for side in [0.0, 1.0, 2.0, 3.0, 10.0, 100_000.0] {
                for other in [0.0, 1.0, 2.0, 3.0, 10.0, 100_000.0] {
                    let shapes = drawing.guide([(5.0, 5.0), (5.0 + side, 5.0 + other)], guide);
                    assert!(shapes.len() < 40, "{guide:?}");
                    assert!(side.min(other) > 2.0 || shapes.is_empty(), "{guide:?}");
                }
            }
        }
    }
}
