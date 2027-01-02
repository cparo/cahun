//! What lies over the photo while a compose edit is in use: its frame, a shade over what is beyond it, its guide and the protractor. This is where they
//! are, and what of the frame a press takes hold of. Nothing here puts anything on the screen, so that all of it can be tested
//! without a window.
//!
//! Unless it says otherwise, places are in physical pixels from the top left corner of the photo's area, as in `zoom`.

use editor_core::compose::Guide;
use editor_core::frame::Frame;
use editor_core::part::Part;
use editor_core::placing::{End, Grip};
use iced::Color;

use crate::previews::Size;
use crate::shapes::Shape;
use crate::zoom::Zoom;

mod guides;
mod protractor;

pub use protractor::Hand;

/// How close to an edge of the frame a press takes it, on either side and in logical pixels.
const EDGE_REACH: f32 = 9.0;

/// How close to a corner a press on an edge takes the corner.
const CORNER_REACH: f32 = 20.0;

/// How long and thick the marks at the corners are, and those in the middle of the edges. They lie inside the frame, so that
/// they can be seen where that reaches the end of the area.
const MARK: (f32, f32) = (20.0, 3.0);

/// An edge that is shorter than this has no mark in its middle.
const MARKED_EDGE: f32 = 90.0;

/// The length of a dash and of the gap after it, in the edges of a proposal.
const DASH: (f32, f32) = (8.0, 6.0);

/// The frame's edges and marks.
const LIGHT: Color = Color::from_rgb(0.95, 0.95, 0.95);

/// Beside them, so that they stand out from a bright photo.
const DARK: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.7);

/// The guides, the grid and the protractor: fully saturated red (`docs/architecture/compose.md` "Compose overlays").
const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

/// What lies over the photo beyond the frame.
const SHADE: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.6);

/// The same while the frame is only a proposal.
const PROPOSAL_SHADE: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.35);

/// What the window shows of a compose edit in use. Places are in pixels of the picture shown, at full size and from its top
/// left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComposeView {
    /// The corners of the area that the frame can lie in, clockwise. What is shown beside it is not photo.
    pub area: [[f64; 2]; 4],
    /// The frame. `None` if the edit is skipped.
    pub frame: Option<Part>,
    /// Whether the frame is not placed yet.
    pub is_proposal: bool,
    /// The lines inside the frame that help to place it.
    pub guide: Guide,
    /// The pivot, in the middle of the protractor. `None` while straightening is off.
    pub pivot: Option<[f64; 2]>,
    /// Whether the angle is changing, so that the fine grid shows.
    pub is_turning: bool,
}

/// Where this place of the whole upright photo is in a picture with this frame, in pixels from its top left corner.
pub fn picture_place(frame: &Frame, place: [f64; 2]) -> [f64; 2] {
    let [x, y] = frame.pose().from_photo(place);
    [x - frame.part().left as f64, y - frame.part().top as f64]
}

/// How a picture lies on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// Where its top left corner is. This can be between two pixels while the photo turns.
    corner: [f64; 2],
    /// How many physical pixels there are for each of the picture, across and down.
    steps: [f64; 2],
    /// How large it is at full size.
    full: Size,
    /// How many physical pixels wide a logical one is.
    scale: f32,
}

impl Screen {
    /// That of a picture with this full size, in an area of the size `room`.
    pub fn new(zoom: &Zoom, full: Size, room: Size, scale: f32) -> Self {
        let (corner, steps) = zoom.exact_place(full, room);
        Self {
            corner,
            steps,
            full,
            scale,
        }
    }

    /// Where this place in the picture is.
    fn exactly(&self, place: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|axis| self.corner[axis] + place[axis] * self.steps[axis])
    }

    /// The same as the graphics processor gets it.
    fn of(&self, place: [f64; 2]) -> (f32, f32) {
        let [x, y] = self.exactly(place);
        (x as f32, y as f32)
    }

    /// Which place in the picture is here.
    pub fn picture_place(&self, (x, y): (f32, f32)) -> [f64; 2] {
        let at = [f64::from(x), f64::from(y)];
        [0, 1].map(|axis| (at[axis] - self.corner[axis]) / self.steps[axis])
    }

    /// The two opposite corners of this part of the picture, on whole pixels.
    fn rectangle(&self, part: &Part) -> [(f32, f32); 2] {
        let [from, _, to, _] = part.corners().map(|corner| self.of(corner));
        [from, to].map(|(x, y)| (x.round(), y.round()))
    }
}

/// Which end of a line from `start` to `end` is within reach of this place. Inside a short line, each end reaches over a third of
/// it only, so that there is something between them.
fn end_at(at: f32, (start, end): (f32, f32), reach: f32) -> Option<End> {
    let inside = reach.min((end - start) / 3.0);
    if (start - reach..=start + inside).contains(&at) {
        Some(End::Start)
    } else if (end - inside..=end + reach).contains(&at) {
        Some(End::End)
    } else {
        None
    }
}

impl ComposeView {
    /// What of the frame a press takes hold of here. `None` beside it.
    pub fn grip(&self, screen: &Screen, (x, y): (f32, f32)) -> Option<Grip> {
        let [(left, top), (right, bottom)] = screen.rectangle(&self.frame?);
        let across = |reach: f32| end_at(x, (left, right), reach * screen.scale);
        let down = |reach: f32| end_at(y, (top, bottom), reach * screen.scale);
        let is_inside = |at: f32, start: f32, end: f32| (start..end).contains(&at);
        let (is_across, is_down) = (is_inside(x, left, right), is_inside(y, top, bottom));
        let grip = if let Some(end) = across(EDGE_REACH) {
            Grip {
                across: Some(end),
                down: down(CORNER_REACH),
            }
        } else {
            let down = down(EDGE_REACH);
            Grip {
                across: down.and_then(|_| across(CORNER_REACH)),
                down,
            }
        };
        let is_on_it = (is_across || grip.across.is_some()) && (is_down || grip.down.is_some());
        is_on_it.then_some(grip)
    }

    /// What it looks like, in logical pixels, in an area of the size `room`. That starts at the place `corner` of what is
    /// drawn, in physical ones. What is not photo gets the color `surround`.
    pub fn shapes(
        &self,
        screen: &Screen,
        room: Size,
        corner: (f32, f32),
        surround: Color,
    ) -> Vec<Shape> {
        let drawing = Drawing {
            room,
            corner,
            scale: screen.scale,
        };
        let mut shapes = Vec::new();
        let frame = self.frame.map(|frame| screen.rectangle(&frame));
        let whole = screen.rectangle(&Part::whole((
            screen.full.0 as usize,
            screen.full.1 as usize,
        )));
        if let Some(frame) = frame {
            let shade = if self.is_proposal {
                PROPOSAL_SHADE
            } else {
                SHADE
            };
            shapes.extend(drawing.around(whole, frame, shade));
        }
        let area = self.area.map(|corner| screen.of(corner));
        shapes.extend(drawing.beside(area, surround));
        let pivot = self.pivot.map(|pivot| screen.of(pivot));
        if let Some(frame) = frame {
            shapes.extend(drawing.guide(frame, self.guide));
            if self.is_turning {
                shapes.extend(drawing.grid(frame, pivot));
            }
            shapes.extend(drawing.edges(frame, self.is_proposal));
        }
        match (pivot, frame) {
            (Some(pivot), _) => shapes.extend(drawing.protractor(pivot, area)),
            // Only without the protractor can the frame be dragged.
            (None, Some(frame)) => shapes.extend(drawing.marks(frame)),
            (None, None) => {}
        }
        shapes
    }
}

/// Turns places into shapes.
struct Drawing {
    room: Size,
    corner: (f32, f32),
    scale: f32,
}

impl Drawing {
    /// This many logical pixels, as a whole number of physical ones, so that it is sharp.
    fn pixels(&self, logical: f32) -> f32 {
        (logical * self.scale).round().max(1.0)
    }

    fn logical(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (left, top) = self.corner;
        ((x + left) / self.scale, (y + top) / self.scale)
    }

    /// What is visible of a rectangle, if anything.
    fn rectangle(&self, from: (f32, f32), to: (f32, f32), color: Color) -> Option<Shape> {
        // An area that does not start on a whole pixel can show a little of the next ones.
        let inside = |(x, y): (f32, f32)| {
            let within = |at: f32, room: u32| at.clamp(-1.0, room as f32 + 1.0);
            (within(x, self.room.0), within(y, self.room.1))
        };
        let (from, to) = (inside(from), inside(to));
        let is_visible = from.0 < to.0 && from.1 < to.1;
        is_visible.then(|| Shape::rectangle(self.logical(from), self.logical(to), color))
    }

    /// A shade over `whole` except for `frame`.
    fn around(
        &self,
        [from, to]: [(f32, f32); 2],
        [(left, top), (right, bottom)]: [(f32, f32); 2],
        color: Color,
    ) -> impl Iterator<Item = Shape> {
        let strips = [
            (from, (to.0, top)),
            ((from.0, bottom), to),
            ((from.0, top), (left, bottom)),
            ((right, top), (to.0, bottom)),
        ];
        let strips = strips.map(|(from, to)| self.rectangle(from, to, color));
        strips.into_iter().flatten()
    }

    /// Everything beside the area with these corners, if that is tilted. Otherwise the picture ends with it.
    fn beside(&self, corners: [(f32, f32); 4], color: Color) -> Vec<Shape> {
        // Half a pixel: less than that is only rounding.
        let (first, second) = (corners[0], corners[1]);
        if (first.0 - second.0).abs() < 0.5 || (first.1 - second.1).abs() < 0.5 {
            return Vec::new();
        }
        let (width, height) = (self.room.0 as f32, self.room.1 as f32);
        let middle = (width / 2.0, height / 2.0);
        // A line along each edge that is so thick that it covers everything on the other side.
        let far = 2.0 * (width + height);
        let edges = (0..4).map(|at| (corners[at], corners[(at + 1) % 4]));
        let lines = edges.filter_map(|((x, y), (to_x, to_y))| {
            let length = (to_x - x).hypot(to_y - y);
            let (across, down) = ((to_x - x) / length, (to_y - y) / length);
            let along = (middle.0 - x) * across + (middle.1 - y) * down;
            let closest = (x + along * across, y + along * down);
            let beyond = (middle.0 - closest.0) * down - (middle.1 - closest.1) * across;
            if beyond < -far / 2.0 {
                // All of the room is on this side of the edge.
                return None;
            }
            let center = (closest.0 + far * down, closest.1 - far * across);
            let end = |sign: f32| {
                let end = (center.0 + sign * far * across, center.1 + sign * far * down);
                self.logical(end)
            };
            Some(Shape::line(end(-1.0), end(1.0), far / self.scale, color))
        });
        lines.collect()
    }

    /// The edges of the frame: a light line inside it, and a dark one beside that.
    fn edges(&self, frame: [(f32, f32); 2], is_dashed: bool) -> Vec<Shape> {
        let thick = self.pixels(1.0);
        let [(left, top), (right, bottom)] = frame;
        let mut shapes = Vec::new();
        for (inset, color) in [(thick, DARK), (0.0, LIGHT)] {
            let (left, top) = (left + inset, top + inset);
            let (right, bottom) = (right - inset, bottom - inset);
            let rows = [top, bottom - thick];
            let columns = [left, right - thick];
            let is_dashed = is_dashed && inset == 0.0;
            for row in rows {
                for (start, end) in self.dashes((left, right), self.room.0, is_dashed) {
                    shapes.extend(self.rectangle((start, row), (end, row + thick), color));
                }
            }
            for column in columns {
                for (start, end) in self.dashes((top, bottom), self.room.1, is_dashed) {
                    shapes.extend(self.rectangle((column, start), (column + thick, end), color));
                }
            }
        }
        shapes
    }

    /// The parts of this line that are drawn, of those that can be seen in a room this long.
    fn dashes(&self, (start, end): (f32, f32), room: u32, is_dashed: bool) -> Vec<(f32, f32)> {
        if !is_dashed {
            return vec![(start, end)];
        }
        let (dash, gap) = (self.pixels(DASH.0), self.pixels(DASH.1));
        let skipped = (-start / (dash + gap)).floor().max(0.0);
        let first = start + skipped * (dash + gap);
        let last = end.min(room as f32);
        let starts = (0_u16..).map(|number| first + f32::from(number) * (dash + gap));
        let starts = starts.take_while(|start| *start < last);
        starts
            .map(|start| (start, (start + dash).min(end)))
            .collect()
    }

    /// The marks at the corners and edges, which show where the frame can be taken.
    fn marks(&self, [(left, top), (right, bottom)]: [(f32, f32); 2]) -> Vec<Shape> {
        let (width, height) = (right - left, bottom - top);
        let (long, thick) = (self.pixels(MARK.0), self.pixels(MARK.1));
        let (wide, high) = (
            long.min(width / 3.0).round(),
            long.min(height / 3.0).round(),
        );
        let (flat, steep) = (thick.min(height / 3.0), thick.min(width / 3.0));
        let mut marks = Vec::new();
        for row in [top, bottom - flat] {
            marks.extend([left, right - wide].map(|x| ((x, row), (x + wide, row + flat))));
        }
        for column in [left, right - steep] {
            let ends = [top, bottom - high];
            marks.extend(ends.map(|y| ((column, y), (column + steep, y + high))));
        }
        let least = self.pixels(MARKED_EDGE);
        if width >= least {
            let x = (left + (width - long) / 2.0).round();
            marks.extend([top, bottom - flat].map(|y| ((x, y), (x + long, y + flat))));
        }
        if height >= least {
            let y = (top + (height - long) / 2.0).round();
            marks.extend([left, right - steep].map(|x| ((x, y), (x + steep, y + long))));
        }
        let rim = self.pixels(1.0);
        // The rim does not reach out of the frame, where the shade is dark enough.
        let rims = marks.iter().map(|((x, y), (to_x, to_y))| {
            let from = ((x - rim).max(left), (y - rim).max(top));
            let to = ((to_x + rim).min(right), (to_y + rim).min(bottom));
            self.rectangle(from, to, DARK)
        });
        let lights = marks
            .iter()
            .map(|(from, to)| self.rectangle(*from, *to, LIGHT));
        rims.chain(lights).flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use iced::Rectangle;

    use super::*;
    use crate::screen::{Screen as Window, WINDOW, skipped};
    use crate::shapes::Shapes;

    /// The color beside the photo.
    pub(super) const BESIDE: Color = Color::from_rgb(0.0, 0.0, 1.0);

    /// A picture of 2000 x 1000 pixels at a fifth of its size, which starts 50 pixels from the left and 100 from the top.
    pub(super) fn screen(scale: f32) -> Screen {
        Screen {
            corner: [50.0, 100.0],
            steps: [0.2; 2],
            full: (2000, 1000),
            scale,
        }
    }

    pub(super) fn part(left: usize, top: usize, width: usize, height: usize) -> Part {
        Part {
            left,
            top,
            width,
            height,
        }
    }

    pub(super) fn view(frame: Part) -> ComposeView {
        ComposeView {
            area: Part::whole((2000, 1000)).corners(),
            frame: Some(frame),
            is_proposal: false,
            guide: Guide::None,
            pivot: None,
            is_turning: false,
        }
    }

    #[test]
    fn test_grip_takes_corners_before_edges_before_the_frame() {
        // From (150, 150) to (350, 250) on the screen.
        let view = view(part(500, 250, 1000, 500));
        let (start, end) = (Some(End::Start), Some(End::End));
        for (at, expected) in [
            ((250.0, 200.0), Some((None, None))),
            ((150.0, 200.0), Some((start, None))),
            ((142.0, 200.0), Some((start, None))),
            ((158.0, 200.0), Some((start, None))),
            ((160.0, 200.0), Some((None, None))),
            ((355.0, 200.0), Some((end, None))),
            ((250.0, 143.0), Some((None, start))),
            ((250.0, 257.0), Some((None, end))),
            ((150.0, 150.0), Some((start, start))),
            ((145.0, 145.0), Some((start, start))),
            // Along an edge, a corner reaches further.
            ((167.0, 152.0), Some((start, start))),
            ((345.0, 235.0), Some((end, end))),
            ((335.0, 252.0), Some((end, end))),
            ((340.0, 145.0), Some((end, start))),
            ((140.0, 200.0), None),
            ((250.0, 262.0), None),
            ((20.0, 20.0), None),
        ] {
            let expected = expected.map(|(across, down)| Grip { across, down });
            assert_eq!(view.grip(&screen(1.0), at), expected, "{at:?}");
        }
        // With two pixels for each logical one, all of it reaches twice as far.
        let left = Grip {
            across: start,
            down: None,
        };
        assert_eq!(view.grip(&screen(2.0), (133.0, 200.0)), Some(left));
        let skipped = ComposeView {
            frame: None,
            ..view
        };
        assert_eq!(skipped.grip(&screen(1.0), (250.0, 200.0)), None);
    }

    #[test]
    fn test_grip_can_take_every_part_of_a_tiny_frame() {
        // 6 x 4 pixels on the screen.
        let view = view(part(500, 250, 30, 20));
        let mut found: Vec<Option<Grip>> = Vec::new();
        for x in 130..176 {
            for y in 130..174 {
                let grip = view.grip(&screen(1.0), (x as f32 + 0.5, y as f32 + 0.5));
                if !found.contains(&grip) {
                    found.push(grip);
                }
            }
        }
        // Nine parts, and beside it.
        assert_eq!(found.len(), 10);
    }

    #[test]
    fn test_picture_place_goes_back_from_the_screen() {
        let screen = screen(1.0);
        for place in [[0.0, 0.0], [1000.0, 250.0], [-35.0, 1100.0]] {
            let [x, y] = screen.picture_place(screen.of(place));
            assert!((x - place[0]).abs() < 1e-3 && (y - place[1]).abs() < 1e-3);
        }
    }

    /// Draws this over white, black or gray in a window of its own size. `None` without a graphics processor.
    pub(super) fn drawn(
        window: &mut Window<Shapes>,
        view: &ComposeView,
        screen: &Screen,
    ) -> Result<Vec<[u8; 4]>, Box<dyn Error>> {
        let side = WINDOW as f32;
        let room = (WINDOW as u32, WINDOW as u32);
        let shapes = view.shapes(screen, room, (0.0, 0.0), BESIDE);
        let whole = Rectangle {
            x: 0.0,
            y: 0.0,
            width: side / screen.scale,
            height: side / screen.scale,
        };
        window.draw(&Shapes(shapes), whole, screen.scale)
    }

    #[test]
    fn test_shapes_shade_what_is_beyond_the_frame_and_hide_what_is_no_photo()
    -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        for scale in [1.0, 2.0] {
            let mut view = view(part(500, 250, 1000, 500));
            let of = |pixels: &[[u8; 4]], x: usize, y: usize| pixels[y * WINDOW + x];
            let pixels = drawn(&mut window, &view, &screen(scale))?;
            // Nothing is drawn beside the picture or inside the frame.
            assert_eq!(of(&pixels, 20, 200), [0; 4]);
            assert_eq!(of(&pixels, 250, 190), [0; 4]);
            let shade = of(&pixels, 100, 200);
            assert!(shade[3] > 0 && shade[..3] == [0; 3], "{shade:?}");
            // The edge starts with the frame's first pixel, and is light.
            assert_eq!(of(&pixels, 149, 190), shade);
            assert!(of(&pixels, 150, 190)[0] > 200);
            // A proposal has gaps in it, and less shade.
            view.is_proposal = true;
            let pixels = drawn(&mut window, &view, &screen(scale))?;
            assert!(of(&pixels, 100, 200)[3] < shade[3]);
            let edge: Vec<u8> = (175..230).map(|y| of(&pixels, 150, y)[0]).collect();
            assert!(edge.contains(&0) && edge.iter().any(|light| *light > 200));
            // A photo that lies askew has no corners in the picture.
            view.area = [
                [500.0, 0.0],
                [2000.0, 500.0],
                [1500.0, 1000.0],
                [0.0, 500.0],
            ];
            let pixels = drawn(&mut window, &view, &screen(scale))?;
            for (x, y) in [(55, 105), (445, 105), (445, 295), (55, 295), (20, 20)] {
                assert_eq!(of(&pixels, x, y), [0, 0, 255, 255], "{x}, {y}");
            }
            assert_eq!(of(&pixels, 250, 190), [0; 4]);
            assert_eq!(of(&pixels, 160, 190)[2], 0);
        }
        Ok(())
    }

    #[test]
    fn test_shapes_are_few_however_large_the_picture_is() {
        let mut view = view(part(0, 0, 2000, 1000));
        view.is_proposal = true;
        view.pivot = Some([1000.0, 400.0]);
        view.is_turning = true;
        let screen = Screen {
            corner: [-15_000.0, -9000.0],
            steps: [16.0, 24.0],
            ..screen(1.0)
        };
        assert!(view.shapes(&screen, (1000, 800), (0.0, 0.0), BESIDE).len() < 500);
    }
}
