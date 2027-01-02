//! The protractor, which turns the photo around a pivot, and the fine grid that shows while it turns.
//!
//! Both are still while the photo turns under them. Everything is counted from the pivot, and that is held where it is.

use iced::Color;

use super::{ComposeView, Drawing, Screen};
use crate::shapes::Shape;

/// The radius of the ring, in logical pixels.
const RING: f32 = 128.0;

/// How many degrees there are from one tick to the next.
const TICK_STEP: u16 = 5;

/// How far a tick reaches into the ring, in logical pixels.
const TICK: f32 = 8.0;

/// How far apart the lines of the fine grid are, in logical pixels.
const CELL: f32 = 32.0;

/// Fully saturated red (`docs/architecture/compose.md` "Compose overlays").
const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

/// What a press on the protractor is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// Outside the ring, or on it: to turn the photo.
    Turn,
    /// Inside the ring: to move the pivot.
    Pivot,
}

impl ComposeView {
    /// What a press on the protractor is for here. `None` while it is not shown.
    pub fn hand(&self, screen: &Screen, at: (f32, f32)) -> Option<Hand> {
        let [x, y] = self.beside_pivot(screen, at)?;
        let is_inside = x.hypot(y) < f64::from(RING * screen.scale);
        Some(if is_inside { Hand::Pivot } else { Hand::Turn })
    }

    /// How far this place is from the pivot, to the right and down in physical pixels. `None` while the protractor is not shown.
    pub fn beside_pivot(&self, screen: &Screen, (x, y): (f32, f32)) -> Option<[f64; 2]> {
        let [across, down] = screen.exactly(self.pivot?);
        Some([f64::from(x) - across, f64::from(y) - down])
    }
}

/// Where a level line at this height enters and leaves the photo, which has these corners. Each is a place across and down, or for an upright
/// line down and across. `None` if the line misses the photo.
fn crossed(corners: [(f32, f32); 4], at: f32) -> Option<(f32, f32)> {
    let edges = (0..4).map(|edge| (corners[edge], corners[(edge + 1) % 4]));
    let crossings = edges.filter_map(|((x, y), (to_x, to_y))| {
        let is_crossed = y != to_y && (y.min(to_y)..=y.max(to_y)).contains(&at);
        is_crossed.then_some(x + (at - y) / (to_y - y) * (to_x - x))
    });
    crossings.fold(None, |range: Option<(f32, f32)>, x| {
        let (low, high) = range.unwrap_or((x, x));
        Some((low.min(x), high.max(x)))
    })
}

impl Drawing {
    /// Where a line starts whose middle is to be here, so that it covers whole pixels.
    fn start(&self, middle: f32) -> f32 {
        (middle - self.pixels(1.0) / 2.0).round()
    }

    /// The cross-hair through the pivot, as far as the photo with these corners reaches, and the ring around it.
    pub(super) fn protractor(&self, pivot: (f32, f32), photo: [(f32, f32); 4]) -> Vec<Shape> {
        let thick = self.pixels(1.0);
        let (left, top) = (self.start(pivot.0), self.start(pivot.1));
        // The middle of the lines, so that the ring is around where they cross.
        let middle = (left + thick / 2.0, top + thick / 2.0);
        // A pivot on the photo's edge can be a little beside it through rounding.
        let within = |at: f32, axis: fn(&(f32, f32)) -> f32| {
            let places = photo.iter().map(axis);
            let low = places.clone().fold(f32::INFINITY, f32::min);
            at.clamp(low, places.fold(low, f32::max))
        };
        let level = crossed(photo, within(middle.1, |corner| corner.1));
        let upright = crossed(
            photo.map(|(x, y)| (y, x)),
            within(middle.0, |corner| corner.0),
        );
        let level = level.and_then(|(from, to)| {
            self.rectangle((from.round(), top), (to.round(), top + thick), RED)
        });
        let upright = upright.and_then(|(from, to)| {
            self.rectangle((left, from.round()), (left + thick, to.round()), RED)
        });
        let half = thick / self.scale / 2.0;
        let (x, y) = self.logical(middle);
        let ticks = (0..360 / TICK_STEP).map(|number| {
            let (sin, cos) = f32::from(number * TICK_STEP).to_radians().sin_cos();
            let at = |far: f32| (x + far * sin, y - far * cos);
            Shape::line(at(RING - TICK), at(RING), half, RED)
        });
        let ring = Shape::circle((x, y), RING, half, RED);
        let lines = level.into_iter().chain(upright);
        lines.chain([ring]).chain(ticks).collect()
    }

    /// The fine grid inside the frame. One line in each direction goes through the pivot, or else through the frame's middle.
    pub(super) fn grid(
        &self,
        [(left, top), (right, bottom)]: [(f32, f32); 2],
        pivot: Option<(f32, f32)>,
    ) -> Vec<Shape> {
        let (x, y) = pivot.unwrap_or(((left + right) / 2.0, (top + bottom) / 2.0));
        let (thick, cell) = (self.pixels(1.0), self.pixels(CELL));
        // Those that can be seen, of the lines from one of them on.
        let lines = |through: f32, (from, to): (f32, f32), room: u32| {
            let (from, to) = (from.max(0.0), to.min(room as f32));
            let first = self.start(through);
            let skipped = ((from - first) / cell).ceil();
            let lines = (0_u16..).map(move |number| first + (skipped + f32::from(number)) * cell);
            lines.take_while(move |line| line + thick <= to)
        };
        let columns = lines(x, (left, right), self.room.0);
        let columns = columns.map(|x| self.rectangle((x, top), (x + thick, bottom), RED));
        let rows = lines(y, (top, bottom), self.room.1);
        let rows = rows.map(|y| self.rectangle((left, y), (right, y + thick), RED));
        columns.chain(rows).flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::part::Part;

    use super::super::tests::{drawn, part, screen, view};
    use super::*;
    use crate::screen::{Screen as Window, WINDOW, skipped};

    /// The protractor in the middle of the picture, which is at (250, 200) on the screen.
    fn protractor() -> ComposeView {
        ComposeView {
            pivot: Some([1000.0, 500.0]),
            ..view(Part::whole((2000, 1000)))
        }
    }

    #[test]
    fn test_hand_moves_the_pivot_inside_the_ring_and_turns_from_it_on() {
        let view = protractor();
        for (scale, at, expected) in [
            (1.0, (250.0, 200.0), Hand::Pivot),
            (1.0, (377.9, 200.0), Hand::Pivot),
            (1.0, (378.0, 200.0), Hand::Turn),
            (1.0, (250.0, 72.0), Hand::Turn),
            // Also beside the photo.
            (1.0, (-900.0, 5000.0), Hand::Turn),
            // With two pixels for each logical one, the ring is twice as large.
            (2.0, (505.0, 200.0), Hand::Pivot),
            (2.0, (506.0, 200.0), Hand::Turn),
        ] {
            assert_eq!(view.hand(&screen(scale), at), Some(expected), "{at:?}");
        }
        let away = view.beside_pivot(&screen(1.0), (240.0, 205.5));
        assert!(away.is_some_and(|[x, y]| (x + 10.0).hypot(y - 5.5) < 1e-9));
        let off = ComposeView {
            pivot: None,
            ..view
        };
        assert_eq!(off.hand(&screen(1.0), (250.0, 200.0)), None);
        assert_eq!(off.beside_pivot(&screen(1.0), (0.0, 0.0)), None);
    }

    #[test]
    fn test_crossed_gives_where_a_line_enters_and_leaves_the_photo() {
        let askew = [(10.0, 0.0), (50.0, 10.0), (40.0, 50.0), (0.0, 40.0)];
        assert_eq!(crossed(askew, 10.0), Some((7.5, 50.0)));
        assert_eq!(crossed(askew, 0.0), Some((10.0, 10.0)));
        assert_eq!(crossed(askew, 51.0), None);
        let level = [(5.0, 0.0), (25.0, 0.0), (25.0, 10.0), (5.0, 10.0)];
        for at in [0.0, 4.0, 10.0] {
            assert_eq!(crossed(level, at), Some((5.0, 25.0)));
        }
    }

    /// How much red is on this pixel. Everything of the protractor is pure red.
    fn red(pixels: &[[u8; 4]], x: usize, y: usize) -> u8 {
        let [red, green, blue, _] = pixels[y * WINDOW + x];
        assert!(red == 0 || (green, blue) == (0, 0), "{x}, {y}");
        red
    }

    #[test]
    fn test_protractor_is_thin_and_red_and_reaches_the_edges_of_the_photo()
    -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        // The frame's light edges stay out of the way.
        let mut view = ComposeView {
            frame: None,
            ..protractor()
        };
        for (scale, thick) in [(1.0, 1), (2.0, 2)] {
            view.pivot = Some([1000.0, 500.0]);
            let pixels = drawn(&mut window, &view, &screen(scale))?;
            // Away from the ring and its ticks, a line covers exactly its pixels.
            let row: Vec<usize> = (0..WINDOW)
                .filter(|x| red(&pixels, *x, 230) > 0)
                .filter(|x| x.abs_diff(250) < 60)
                .collect();
            assert_eq!(row.len(), thick, "{row:?}");
            assert!(row.iter().all(|x| red(&pixels, *x, 230) == 255));
            // It ends where the photo does.
            for x in [50, 449] {
                assert_eq!(red(&pixels, x, 200), 255, "{x}");
            }
            for x in [49, 450] {
                assert_eq!(red(&pixels, x, 200), 0, "{x}");
            }
            assert_eq!((red(&pixels, 250, 100), red(&pixels, 250, 99)), (255, 0));
        }
        // The ring, in all directions. There is nothing between two ticks inside it.
        let pixels = drawn(&mut window, &view, &screen(1.0))?;
        let along = |degrees: f32, far: f32| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            let (x, y) = (250.5 + far * sin, 200.5 - far * cos);
            red(&pixels, x as usize, y as usize)
        };
        for degrees in (0..72).map(|number| number as f32 * 5.0) {
            for (at, far, is_red) in [
                (degrees, 128.0, true),
                (degrees + 2.5, 128.0, true),
                (degrees, 123.0, true),
                (degrees + 2.5, 123.0, false),
                (degrees + 2.5, 131.0, false),
            ] {
                assert_eq!(along(at, far) > 60, is_red, "{at} at {far}");
            }
        }
        // A photo that lies askew has shorter lines through a pivot near its corner.
        view.area = [
            [500.0, 0.0],
            [2000.0, 500.0],
            [1500.0, 1000.0],
            [0.0, 500.0],
        ];
        view.pivot = Some([500.0, 100.0]);
        let pixels = drawn(&mut window, &view, &screen(1.0))?;
        // The line's pixels have their middle at (397.5, 102.5) to (807.5, 102.5) in the picture. That is far from the ring.
        let level: Vec<usize> = (60..240).filter(|x| red(&pixels, *x, 120) == 255).collect();
        assert_eq!((level.first(), level.last()), (Some(&130), Some(&211)));
        Ok(())
    }

    #[test]
    fn test_grid_shows_only_while_the_photo_turns_and_only_in_the_frame()
    -> Result<(), Box<dyn Error>> {
        let Some(mut window) = Window::new()? else {
            return skipped();
        };
        // From (150, 150) to (350, 250) on the screen.
        let mut view = view(part(500, 250, 1000, 500));
        for (pivot, scale, middle) in [
            (None, 1.0, 250_usize),
            (Some([900.0, 400.0]), 1.0, 230),
            (None, 2.0, 250),
        ] {
            (view.pivot, view.is_turning) = (pivot, false);
            let still = drawn(&mut window, &view, &screen(scale))?;
            view.is_turning = true;
            let turning = drawn(&mut window, &view, &screen(scale))?;
            let mut columns = Vec::new();
            for y in 0..WINDOW {
                for x in 0..WINDOW {
                    let at = y * WINDOW + x;
                    if still[at] != turning[at] {
                        assert!((150..350).contains(&x) && (150..250).contains(&y));
                        columns.push((y == 160).then_some(x));
                    }
                }
            }
            // The lines are as far apart as they should be, and go through the pivot or the middle.
            let columns: Vec<usize> = columns.into_iter().flatten().collect();
            let (thick, cell) = (scale as usize, 32 * scale as usize);
            let starts: Vec<usize> = columns.iter().step_by(thick).copied().collect();
            assert!(starts.len() > 2, "{columns:?}");
            // A line of two pixels starts one before its middle.
            let is_line = |x: &usize| (x + thick / 2).abs_diff(middle) % cell == 0;
            assert!(starts.iter().all(is_line), "{starts:?}");
        }
        Ok(())
    }
}
