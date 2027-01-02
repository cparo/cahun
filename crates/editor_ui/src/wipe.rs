//! The wipe: a line across the photo, with the image after the selected step on its left and the finished image on its
//! right. This is where the line is, and what a press on the photo takes hold of. Nothing here puts anything on the
//! screen, so that all of it can be tested without a window.
//!
//! Places are in physical pixels from the top left corner of the photo's area, as in `zoom`.

use std::time::{Duration, Instant};

use editor_core::placing::Grip;
use iced::Color;

use crate::compose_view::Hand;
use crate::previews::Size;
use crate::shapes::Shape;
use crate::zoom::Place;

/// How far beside the line it can be taken, in logical pixels.
const REACH: f32 = 5.0;

/// Half the width of the handle.
const HANDLE: f32 = 13.0;

/// How far beyond the handle's rim that can be taken.
const HANDLE_REACH: f32 = 3.0;

/// The line and its handle.
const LIGHT: Color = Color::from_rgb(0.95, 0.95, 0.95);

/// What the labels of the left and the right side say.
pub const LABELS: [&str; 2] = ["at step", "final image"];

/// The width and height of a label, in logical pixels.
pub const LABEL: (f32, f32) = (84.0, 24.0);

/// The least space between a label and the edges of its side.
const LABEL_MARGIN: f32 = 10.0;

/// How long the labels stay after the user lets go of the line.
const LABELS_STAY: Duration = Duration::from_secs(5);

/// Around the line, and the arrows on the handle, so that both stand out from a bright photo.
const DARK: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.6);

/// Where the line is: the share of the photo that is to the left of it, of what is visible of the photo. So the line is
/// always on the visible part, whatever is done to the zoom and the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wipe {
    share: f64,
}

/// In the center.
impl Default for Wipe {
    fn default() -> Self {
        Self { share: 0.5 }
    }
}

impl Wipe {
    /// The line on a photo at this place, in an area of the size `room`. `None` if nothing of the photo is visible.
    pub fn line(&self, place: &Place, room: Size) -> Option<Line> {
        let visible = |corner: i64, side: u32, room: u32| {
            let (start, end) = (corner.max(0), (corner + i64::from(side)).min(room.into()));
            (start < end).then_some((start, end))
        };
        let columns = visible(place.corner.0, place.size.0, room.0)?;
        let rows = visible(place.corner.1, place.size.1, room.1)?;
        let width = (columns.1 - columns.0) as f64;
        Some(Line {
            x: columns.0 + (self.share * width).round() as i64,
            columns,
            rows,
        })
    }
}

/// When the labels of both sides show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Labels {
    /// Not now.
    #[default]
    Hidden,
    /// As long as the user holds the line.
    Held,
    /// Until this time.
    Until(Instant),
}

impl Labels {
    /// From when the user lets go of the line.
    pub fn released(now: Instant) -> Self {
        Self::Until(now + LABELS_STAY)
    }
}

/// The line on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// The first column of the area that belongs to the right side.
    pub x: i64,
    /// The first column in which the photo is visible, and the one after the last.
    columns: (i64, i64),
    /// The same for rows.
    rows: (i64, i64),
}

impl Line {
    /// The wipe with its line here, or as close to it as the photo is visible.
    pub fn moved_to(&self, x: f32) -> Wipe {
        let (start, end) = self.columns;
        let share = (f64::from(x) - start as f64) / (end - start) as f64;
        Wipe {
            share: share.clamp(0.0, 1.0),
        }
    }

    /// The top left corners of the labels of the left and the right side, in logical pixels: in the top corners of the
    /// visible photo. `None` for one that does not fit on its side.
    pub fn labels(&self, scale: f32) -> [Option<(f32, f32)>; 2] {
        let logical = |at: i64| at as f32 / scale;
        let (left, right) = (logical(self.columns.0), logical(self.columns.1));
        let (line, top) = (logical(self.x), logical(self.rows.0) + LABEL_MARGIN);
        let is_high_enough = top + LABEL.1 + LABEL_MARGIN <= logical(self.rows.1);
        let fits =
            |start: f32, end: f32| is_high_enough && end - start >= LABEL.0 + 2.0 * LABEL_MARGIN;
        [
            fits(left, line).then_some((left + LABEL_MARGIN, top)),
            fits(line, right).then_some((right - LABEL_MARGIN - LABEL.0, top)),
        ]
    }

    /// The middle of the handle.
    fn handle(&self) -> (f32, f32) {
        (self.x as f32, (self.rows.0 + self.rows.1) as f32 / 2.0)
    }

    /// Whether a press here takes hold of it, if a logical pixel is this many physical ones wide.
    fn is_under(&self, (x, y): (f32, f32), scale: f32) -> bool {
        let handle = self.handle();
        let is_on_handle = (x - handle.0).hypot(y - handle.1) <= (HANDLE + HANDLE_REACH) * scale;
        let rows = self.rows.0 as f32..self.rows.1 as f32;
        is_on_handle || (rows.contains(&y) && (x - self.x as f32).abs() <= REACH * scale)
    }

    /// What it looks like, in logical pixels. The area starts at the place `corner` of what is drawn, in physical ones.
    pub fn shapes(&self, corner: (f32, f32), scale: f32) -> Vec<Shape> {
        let logical = |(x, y): (f32, f32)| ((x + corner.0) / scale, (y + corner.1) / scale);
        // Whole physical pixels, so that it is sharp.
        let half = scale.round().max(1.0);
        let strip = |half: f32, color| {
            let (top, bottom) = (self.rows.0 as f32, self.rows.1 as f32);
            let from = logical((self.x as f32 - half, top));
            Shape::rectangle(from, logical((self.x as f32 + half, bottom)), color)
        };
        let middle = logical(self.handle());
        let disk = |radius, color| Shape::line(middle, middle, radius, color);
        let arrows = [-1.0, 1.0].into_iter().flat_map(|side| {
            let tip = (middle.0 + side * 8.0, middle.1);
            [-4.0, 4.0].map(|down| {
                let end = (middle.0 + side * 4.0, middle.1 + down);
                Shape::line(tip, end, 1.0, Color::from_rgb(0.2, 0.2, 0.2))
            })
        });
        let mut shapes = vec![
            strip(2.0 * half, DARK),
            disk(HANDLE, DARK),
            strip(half, LIGHT),
            disk(HANDLE - 1.0, LIGHT),
        ];
        shapes.extend(arrows);
        shapes
    }
}

/// What a press on the photo's area takes hold of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Under {
    /// The wipe's line, which is this many physical pixels to the left of the pointer.
    Line(f32),
    /// A place for the white balance picker.
    Place,
    /// The photo, to move it.
    Photo,
    /// This part of a compose edit's frame.
    Frame(Grip),
    /// The protractor.
    Protractor(Hand),
    /// Nothing.
    Nothing,
}

/// What a press takes hold of here. `line` is there only while the wipe is shown, `is_picking` tells whether the
/// white balance picker is in use, and `can_move` whether some of the photo is out of view.
///
/// The picker takes every press, as the wipe is hidden then. Otherwise the line comes before the photo, since a photo
/// can be taken elsewhere too.
pub fn under(
    at: (f32, f32),
    line: Option<&Line>,
    scale: f32,
    is_picking: bool,
    can_move: bool,
) -> Under {
    if is_picking {
        return Under::Place;
    }
    match line.filter(|line| line.is_under(at, scale)) {
        Some(line) => Under::Line(at.0 - line.x as f32),
        None if can_move => Under::Photo,
        None => Under::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zoom::{Level, Zoom};

    const FULL: Size = (6000, 4000);

    /// The line at this share, on a photo of this size that is shown at this level and moved this far.
    fn line(
        share: f64,
        level: Level,
        moved: (f32, f32),
        full: Size,
        room: Size,
    ) -> Result<Line, &'static str> {
        let mut zoom = Zoom::default();
        zoom.zoom_to(level, full, room);
        zoom.move_by(moved, full, room);
        let line = Wipe { share }.line(&zoom.place(full, room), room);
        line.ok_or("no line")
    }

    #[test]
    fn test_line_starts_in_the_center_and_can_be_reached_everywhere() -> Result<(), &'static str> {
        // A wide, a high and a small photo, in areas of several shapes.
        for full in [FULL, (4000, 6000), (90, 60)] {
            for room in [(1500, 1000), (300, 900), (2001, 301), (40, 40)] {
                for level in Level::ALL {
                    for moved in [(0.0, 0.0), (1e6, 1e6), (-1e6, 300.0)] {
                        let middle = line(0.5, level, moved, full, room)?;
                        assert!((middle.x - i64::from(room.0) / 2).abs() <= 1);
                        for share in [0.0, 0.2, 0.5, 1.0] {
                            let line = line(share, level, moved, full, room)?;
                            let (x, y) = line.handle();
                            assert!((0.0..=room.0 as f32).contains(&x));
                            assert!((0.0..=room.1 as f32).contains(&y));
                            // A press inside the area, at its edge at the worst.
                            let x = x.min(room.0 as f32 - 1.0);
                            let found = under((x, y), Some(&line), 1.0, false, true);
                            assert!(matches!(found, Under::Line(_)), "{full:?}, {room:?}");
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_moved_to_puts_the_line_there() -> Result<(), &'static str> {
        let room = (1500, 1000);
        for level in Level::ALL {
            let start = line(0.5, level, (0.0, 0.0), FULL, room)?;
            for (x, expected) in [
                (200.0, 200),
                (0.0, 0),
                (1500.0, 1500),
                (-70.0, 0),
                (1e9, 1500),
            ] {
                let share = start.moved_to(x).share;
                assert_eq!(line(share, level, (0.0, 0.0), FULL, room)?.x, expected);
            }
        }
        // A high photo in its middle, from 417 to 1083.
        let high = line(0.5, Level::Fit, (0.0, 0.0), (4000, 6000), room)?;
        let share = high.moved_to(100.0).share;
        assert_eq!(
            line(share, Level::Fit, (0.0, 0.0), (4000, 6000), room)?.x,
            417
        );
        Ok(())
    }

    #[test]
    fn test_under_prefers_the_picker_and_then_the_line() -> Result<(), &'static str> {
        let line = line(0.5, Level::Full, (0.0, 0.0), FULL, (1000, 600))?;
        for (at, scale, expected) in [
            // The line, all along it and a little beside it.
            ((500.0, 0.0), 1.0, Under::Line(0.0)),
            ((505.0, 599.0), 1.0, Under::Line(5.0)),
            ((494.5, 50.0), 1.0, Under::Photo),
            ((494.5, 50.0), 2.0, Under::Line(-5.5)),
            // The handle is wider.
            ((484.0, 300.0), 1.0, Under::Line(-16.0)),
            ((484.0, 310.0), 1.0, Under::Photo),
            ((484.0, 310.0), 2.0, Under::Line(-16.0)),
            ((700.0, 300.0), 1.0, Under::Photo),
        ] {
            assert_eq!(
                under(at, Some(&line), scale, false, true),
                expected,
                "{at:?}"
            );
            // Without anywhere to move the photo, the line is still there.
            let fitted = match expected {
                Under::Photo => Under::Nothing,
                line => line,
            };
            assert_eq!(under(at, Some(&line), scale, false, false), fitted);
            assert_eq!(under(at, Some(&line), scale, true, true), Under::Place);
            assert_eq!(under(at, None, scale, true, false), Under::Place);
            assert_eq!(under(at, None, scale, false, true), Under::Photo);
            assert_eq!(under(at, None, scale, false, false), Under::Nothing);
        }
        Ok(())
    }

    #[test]
    fn test_labels_are_in_the_photos_corners_where_they_fit() -> Result<(), &'static str> {
        let room = (1500, 1000);
        let at = |x: f32, scale| -> Result<_, &'static str> {
            let start = line(0.5, Level::Full, (0.0, 0.0), FULL, room)?;
            let wipe = start.moved_to(x);
            let line = line(wipe.share, Level::Full, (0.0, 0.0), FULL, room)?;
            Ok(line.labels(scale))
        };
        let (left, right) = (Some((10.0, 10.0)), Some((1406.0, 10.0)));
        assert_eq!(at(750.0, 1.0)?, [left, right]);
        // A label and its margins are 104 wide.
        assert_eq!(at(104.0, 1.0)?, [left, right]);
        assert_eq!(at(103.0, 1.0)?, [None, right]);
        assert_eq!(at(1396.0, 1.0)?, [left, right]);
        assert_eq!(at(1397.0, 1.0)?, [left, None]);
        // They take twice as many physical pixels here.
        assert_eq!(at(207.0, 2.0)?, [None, Some((656.0, 10.0))]);
        assert_eq!(at(208.0, 2.0)?, [left, Some((656.0, 10.0))]);
        // A high photo, from 417 to 1084.
        let high = line(0.5, Level::Fit, (0.0, 0.0), (4000, 6000), room)?;
        assert_eq!(high.labels(1.0), [Some((427.0, 10.0)), Some((990.0, 10.0))]);
        // A photo too narrow, and one too low.
        let narrow = line(0.5, Level::Fit, (0.0, 0.0), (100, 1000), room)?;
        assert_eq!(narrow.labels(1.0), [None; 2]);
        let low = line(0.5, Level::Fit, (0.0, 0.0), (6000, 160), room)?;
        assert_eq!(low.labels(1.0), [None; 2]);
        Ok(())
    }

    #[test]
    fn test_line_needs_a_visible_photo() {
        let place = Zoom::default().place(FULL, (0, 500));
        assert!(Wipe::default().line(&place, (0, 500)).is_none());
    }
}
