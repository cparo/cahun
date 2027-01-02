//! How large the photo is shown, and where it is in its area. Nothing here draws, so that all of it can be tested
//! without a window.
//!
//! Sizes and places on the screen are in physical pixels, and places are counted from the area's top left corner.

use std::ops::Range;

use editor_core::part::Part;
use editor_core::reduce::fitted_size;

use crate::previews::{Size, View};

/// The widest and highest that the visible part of a photo can be. Every graphics processor that iced accepts can hold
/// a picture of this size and one pixel more on each side.
const MAX_ROOM: u32 = 8190;

/// How large the photo is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// All of it, as large as it fits, but never enlarged.
    Fit,
    /// Half as wide and high as it is.
    Half,
    /// One of its pixels on each of the screen's.
    Full,
    /// Each of its pixels as a square of 2 x 2.
    Double,
    /// Each of its pixels as a square of 4 x 4.
    Quadruple,
}

impl Level {
    /// Every level, in the order of the menu.
    pub const ALL: [Self; 5] = [
        Self::Fit,
        Self::Half,
        Self::Full,
        Self::Double,
        Self::Quadruple,
    ];

    /// What the user calls it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fit => "Fit",
            Self::Half => "50%",
            Self::Full => "100%",
            Self::Double => "200%",
            Self::Quadruple => "400%",
        }
    }

    /// Whether the photo's own pixels are shown, and not fewer.
    pub fn is_full_size(self) -> bool {
        matches!(self, Self::Full | Self::Double | Self::Quadruple)
    }

    /// How wide and high a photo of the size `full` is on the screen, in an area of the size `room`.
    fn shown_size(self, full: Size, room: Size) -> Size {
        let times = |factor| (full.0 * factor, full.1 * factor);
        match self {
            Self::Fit => {
                let usize = |(width, height): Size| (width as usize, height as usize);
                let (width, height) = fitted_size(usize(full), usize(room));
                (width as u32, height as u32)
            }
            Self::Half => (full.0.div_ceil(2), full.1.div_ceil(2)),
            Self::Full => full,
            Self::Double => times(2),
            Self::Quadruple => times(4),
        }
    }
}

/// How large the photo is shown, and which place in it is in the middle of the area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zoom {
    level: Level,
    /// The place as shares of the photo's width and height. The area's size may not allow it: then the closest that
    /// it allows is shown ([`allowed_middle`]).
    middle: [f64; 2],
    /// What holds the photo instead of these while it is turned, with the place held, in pixels of the picture.
    held: Option<(Anchor, [f64; 2])>,
}

/// What keeps a place of the photo where it is on the screen while the photo turns around it, and the photo as large as it was. The
/// picture of a turned photo has another size at each angle, so without this the place would wander.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    /// How large a pixel of the photo is on the screen.
    scale: f64,
    /// How far the place is from the middle of the area, to the right and down.
    from_middle: [f64; 2],
}

/// The whole photo at first.
impl Default for Zoom {
    fn default() -> Self {
        Self {
            level: Level::Fit,
            middle: [0.5; 2],
            held: None,
        }
    }
}

impl Zoom {
    /// How large the photo is shown.
    pub fn level(&self) -> Level {
        self.level
    }

    /// Shows a photo of the size `full` at this level, in an area of the size `room`. What is in the middle stays there.
    pub fn zoom_to(&mut self, level: Level, full: Size, room: Size) {
        self.middle = self.shown_middle(full, room);
        self.level = level;
    }

    /// Goes to the next level at which the photo is larger, or smaller if not `is_in`. Does nothing at the last.
    pub fn step(&mut self, is_in: bool, full: Size, room: Size) {
        let side = |level: &Level| {
            let (width, height) = level.shown_size(full, room);
            width.max(height)
        };
        let now = side(&self.level);
        // Of two that are equally large, the first counts, which is fitting the photo.
        let next = if is_in {
            let larger = Level::ALL.into_iter().filter(|level| side(level) > now);
            larger.min_by_key(side)
        } else {
            let smaller = Level::ALL.into_iter().filter(|level| side(level) < now);
            smaller.rev().max_by_key(side)
        };
        if let Some(level) = next {
            self.zoom_to(level, full, room);
        }
    }

    /// Moves the photo this far to the right and down, but not so far that its edges come into an area that it fills.
    pub fn move_by(&mut self, (right, down): (f32, f32), full: Size, room: Size) {
        let size = self.level.shown_size(full, room);
        let [across, along] = self.shown_middle(full, room);
        self.middle = [
            across - f64::from(right) / f64::from(size.0),
            along - f64::from(down) / f64::from(size.1),
        ];
        self.middle = self.shown_middle(full, room);
    }

    /// Whether part of the photo lies outside the area, so that it can be moved.
    pub fn can_move(&self, full: Size, room: Size) -> bool {
        let size = self.level.shown_size(full, room);
        size.0 > room.0 || size.1 > room.1
    }

    /// What keeps this place of the picture where it is now. That is in pixels of the picture, which has the size `full`.
    pub fn anchor(&self, at: [f64; 2], full: Size, room: Size) -> Anchor {
        let (corner, steps) = self.exact_place(full, room);
        let scale = match (self.held, self.level) {
            (Some((anchor, _)), _) => anchor.scale,
            (None, Level::Half) => 0.5,
            // The longer side was rounded less.
            (None, _) if full.0 >= full.1 => steps[0],
            (None, _) => steps[1],
        };
        let middle = [f64::from(room.0) / 2.0, f64::from(room.1) / 2.0];
        let from_middle = [0, 1].map(|axis| corner[axis] + at[axis] * steps[axis] - middle[axis]);
        Anchor { scale, from_middle }
    }

    /// The same level with the photo held there by this place of the picture, also where that leaves part of the area empty.
    pub fn held_by(&self, anchor: Anchor, at: [f64; 2]) -> Self {
        Self {
            held: Some((anchor, at)),
            ..*self
        }
    }

    /// Shows a photo of the size `full` at the same level again, with this place as close to where the anchor held it as the
    /// photo's edges allow.
    pub fn let_go(&mut self, anchor: Anchor, at: [f64; 2], full: Size, room: Size) {
        self.held = None;
        let size = self.level.shown_size(full, room);
        let middle = |axis: usize, full: u32, size: u32| {
            let (full, size) = (f64::from(full), f64::from(size));
            at[axis] / full - anchor.from_middle[axis] / size
        };
        self.middle = [middle(0, full.0, size.0), middle(1, full.1, size.1)];
        self.middle = self.shown_middle(full, room);
    }

    /// How large a photo of the size `full` is on the screen.
    fn shown_size(&self, full: Size, room: Size) -> Size {
        let Some((anchor, _)) = self.held else {
            return self.level.shown_size(full, room);
        };
        let side = |full: u32| (f64::from(full) * anchor.scale).round().max(1.0) as u32;
        (side(full.0), side(full.1))
    }

    /// Where the photo's corner is, and how large its pixels are across and down. [`place`](Self::place) has the corner on a whole pixel.
    /// For a photo that is held, this is where it is without that, so that what is drawn over it does not tremble.
    pub fn exact_place(&self, full: Size, room: Size) -> ([f64; 2], [f64; 2]) {
        let size = self.shown_size(full, room);
        let steps = [
            f64::from(size.0) / f64::from(full.0),
            f64::from(size.1) / f64::from(full.1),
        ];
        let corner = match self.held {
            Some((anchor, at)) => {
                let corner = |axis: usize, room: u32| {
                    f64::from(room) / 2.0 + anchor.from_middle[axis] - at[axis] * steps[axis]
                };
                [corner(0, room.0), corner(1, room.1)]
            }
            None => {
                let (left, top) = self.place(full, room).corner;
                [left as f64, top as f64]
            }
        };
        (corner, steps)
    }

    /// The place in the photo that is in the middle of the area.
    fn shown_middle(&self, full: Size, room: Size) -> [f64; 2] {
        let size = self.level.shown_size(full, room);
        let [across, along] = self.middle;
        [
            allowed_middle(across, size.0, room.0),
            allowed_middle(along, size.1, room.1),
        ]
    }

    /// Where a photo of the size `full` is, in an area of the size `room`.
    pub fn place(&self, full: Size, room: Size) -> Place {
        // The small addition lets a half go the same way whatever was lost in calculating it.
        let whole = |corner: f64| (corner + 0.5 + 1e-6).floor() as i64;
        if self.held.is_some() {
            let ([left, top], _) = self.exact_place(full, room);
            return Place {
                corner: (whole(left), whole(top)),
                size: self.shown_size(full, room),
            };
        }
        let size = self.level.shown_size(full, room);
        let [across, along] = self.shown_middle(full, room);
        let corner = |middle: f64, side: u32, room: u32| {
            whole(f64::from(room) / 2.0 - middle * f64::from(side))
        };
        Place {
            corner: (
                corner(across, size.0, room.0),
                corner(along, size.1, room.1),
            ),
            size,
        }
    }

    /// What to calculate of a photo of the size `full` for an area of the size `room`. `None` without any room.
    ///
    /// With the wipe, `line` is the first column of the area to the right of its line. Each side then gets its columns, and
    /// at least one.
    pub fn view(&self, full: Size, room: Size, line: Option<i64>) -> Option<View> {
        let place = self.place(full, room);
        let size = if self.level.is_full_size() {
            full
        } else {
            place.size
        };
        let view = View::new(size, place.visible(size, room, 0)?);
        let Some(line) = line else {
            return Some(view);
        };
        let width = i64::from(room.0);
        let start = place.corner.0.max(0);
        let end = (place.corner.0 + i64::from(place.size.0)).min(width);
        let side = |columns| place.part_between(size, columns, 0..i64::from(room.1));
        Some(View {
            left: Some(side(start..line.max(start + 1))?),
            right: side(line.min(end - 1)..end)?,
            ..view
        })
    }
}

/// The share of a photo's side that is in the middle of the area, if this one is asked for: the closest with which the
/// area is filled, or the photo's own middle if it is too small for that.
fn allowed_middle(middle: f64, side: u32, room: u32) -> f64 {
    if side <= room {
        return 0.5;
    }
    let half = f64::from(room) / 2.0 / f64::from(side);
    middle.clamp(half, 1.0 - half)
}

/// Where the photo is in its area. Always on whole pixels, so that the photo's pixels meet the screen's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// How far its top left corner is to the right of the area's, and below it.
    pub corner: (i64, i64),
    /// How wide and high the whole photo is.
    pub size: Size,
}

impl Place {
    /// The column and row of the photo, whose full size is `full`, at the middle of this pixel of the area. `None` beside
    /// the photo.
    pub fn photo_pixel(&self, (x, y): (i64, i64), full: Size) -> Option<(usize, usize)> {
        let line = |at: i64, side: u32, full: u32| {
            let (side, full) = (i64::from(side), i64::from(full));
            let is_inside = (0..side).contains(&at);
            is_inside.then(|| ((2 * at + 1) * full / (2 * side)) as usize)
        };
        Some((
            line(x - self.corner.0, self.size.0, full.0)?,
            line(y - self.corner.1, self.size.1, full.1)?,
        ))
    }

    /// The part that is visible of a picture of the whole photo that has this size, if it is drawn here in an area of
    /// the size `room`, or up to `beyond` pixels outside it. `None` if nothing is.
    pub fn visible(&self, picture: Size, room: Size, beyond: i64) -> Option<Part> {
        let line = |room: u32| -beyond..i64::from(room) + beyond;
        let is_any = room.0 > 0 && room.1 > 0;
        is_any.then(|| self.part_between(picture, line(room.0), line(room.1)))?
    }

    /// The part of such a picture that is drawn in these columns and rows of the area. `None` if nothing is.
    pub fn part_between(
        &self,
        picture: Size,
        columns: Range<i64>,
        rows: Range<i64>,
    ) -> Option<Part> {
        let line = |corner: i64, side: u32, picture: u32, shown: Range<i64>| {
            let (side, picture) = (i64::from(side), i64::from(picture));
            let start = (shown.start - corner).max(0);
            let end = (shown.end - corner).min(side);
            // The same rounding as in the shader.
            let pixel = |at: i64| at * picture / side;
            (start < end).then(|| {
                let (first, last) = (pixel(start), pixel(end - 1));
                (first as usize, (last + 1 - first) as usize)
            })
        };
        let (left, width) = line(self.corner.0, self.size.0, picture.0, columns)?;
        let (top, height) = line(self.corner.1, self.size.1, picture.1, rows)?;
        Some(Part {
            left,
            top,
            width,
            height,
        })
    }
}

/// The physical pixels in an area of this width and height in logical ones, each of which is `scale` physical ones
/// wide.
pub fn physical_room((width, height): (f32, f32), scale: f32) -> Size {
    // Only whole pixels count. The small addition makes up for rounding in the area's logical size.
    let physical = |side: f32| ((side * scale + 0.01) as u32).min(MAX_ROOM);
    (physical(width), physical(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Size = (6000, 4000);
    const ROOM: Size = (1501, 1000);

    fn at(level: Level) -> Zoom {
        let mut zoom = Zoom::default();
        zoom.zoom_to(level, FULL, ROOM);
        zoom
    }

    /// The left and top edge, the width and the height of what is visible.
    fn visible(zoom: &Zoom, full: Size, room: Size) -> Option<(Size, [usize; 4])> {
        let View { size, part, .. } = zoom.view(full, room, None)?;
        Some((size, [part.left, part.top, part.width, part.height]))
    }

    #[test]
    fn test_place_shows_each_level_from_the_middle() {
        for (level, corner, size) in [
            (Level::Fit, (1, 0), (1500, 1000)),
            (Level::Half, (-749, -500), (3000, 2000)),
            (Level::Full, (-2249, -1500), (6000, 4000)),
            (Level::Double, (-5249, -3500), (12_000, 8000)),
            (Level::Quadruple, (-11_249, -7500), (24_000, 16_000)),
        ] {
            assert_eq!(at(level).place(FULL, ROOM), Place { corner, size });
        }
        // A photo smaller than the area is in its middle at every level, and not enlarged to fit.
        for (level, corner, size) in [
            (Level::Fit, (701, 475), (99, 50)),
            (Level::Half, (726, 488), (50, 25)),
            (Level::Full, (701, 475), (99, 50)),
        ] {
            assert_eq!(at(level).place((99, 50), ROOM), Place { corner, size });
        }
    }

    #[test]
    fn test_photo_pixel_finds_the_place_at_every_level() {
        for (level, at, expected) in [
            // Four of the photo's pixels for each of the area's.
            (Level::Fit, (1, 0), Some((2, 2))),
            (Level::Fit, (1500, 999), Some((5998, 3998))),
            (Level::Fit, (0, 500), None),
            (Level::Fit, (1501, 500), None),
            (Level::Half, (0, 0), Some((1499, 1001))),
            (Level::Full, (0, 0), Some((2249, 1500))),
            (Level::Full, (1500, 999), Some((3749, 2499))),
            (Level::Double, (0, 0), Some((2624, 1750))),
            (Level::Double, (1, 1), Some((2625, 1750))),
            (Level::Quadruple, (0, 3), Some((2812, 1875))),
            (Level::Quadruple, (3, 4), Some((2813, 1876))),
        ] {
            let place = at_level_place(level);
            assert_eq!(place.photo_pixel(at, FULL), expected, "{level:?}, {at:?}");
        }
        // Reduced to half, an odd side is rounded up, and its last pixel is still inside.
        let mut zoom = Zoom::default();
        zoom.zoom_to(Level::Half, (99, 51), ROOM);
        let place = zoom.place((99, 51), ROOM);
        let last = (place.corner.0 + 49, place.corner.1 + 25);
        assert_eq!(place.photo_pixel(last, (99, 51)), Some((98, 50)));
    }

    /// Where this place of a picture with this full size is on the screen.
    fn seen(zoom: &Zoom, at: [f64; 2], full: Size) -> [f64; 2] {
        let (corner, steps) = zoom.exact_place(full, ROOM);
        [0, 1].map(|axis| corner[axis] + at[axis] * steps[axis])
    }

    fn distance(one: [f64; 2], other: [f64; 2]) -> f64 {
        (one[0] - other[0]).hypot(one[1] - other[1])
    }

    #[test]
    fn test_held_by_keeps_a_place_and_the_scale_in_a_picture_of_another_size() {
        for level in [
            Level::Fit,
            Level::Half,
            Level::Full,
            Level::Double,
            Level::Quadruple,
        ] {
            let mut zoom = at(level);
            zoom.move_by((37.0, -21.0), FULL, ROOM);
            let place = [4100.5, 1200.25];
            let (anchor, start) = (zoom.anchor(place, FULL, ROOM), seen(&zoom, place, FULL));
            // Nothing changes at first.
            assert_eq!(
                zoom.held_by(anchor, place).place(FULL, ROOM),
                zoom.place(FULL, ROOM)
            );
            let (mut last, full) = (zoom, (7111, 5333));
            for turned in [[4700.0, 900.0], [5000.0, 2000.5], [10.0, 5300.0]] {
                let held = zoom.held_by(anchor, turned);
                assert!(distance(seen(&held, turned, full), start) < 1e-6);
                assert_eq!(held.level(), level);
                let (size, before) = (held.place(full, ROOM).size, zoom.place(FULL, ROOM).size);
                let scales = [size.0 as f64 / 7111.0, before.0 as f64 / 6000.0];
                assert!((scales[0] - scales[1]).abs() * 6000.0 < 1.0, "{scales:?}");
                // What is drawn lies on whole pixels, as close as they allow.
                let (exact, place) = (held.exact_place(full, ROOM).0, held.place(full, ROOM));
                let whole = [place.corner.0 as f64, place.corner.1 as f64];
                assert!((0..2).all(|axis| (exact[axis] - whole[axis]).abs() <= 0.501));
                // Holding what is held already changes nothing.
                let again = held.anchor(turned, full, ROOM);
                let held_again = zoom.held_by(again, turned);
                assert!(distance(seen(&held_again, turned, full), start) < 1e-6);
                last = held;
            }
            last.let_go(anchor, [5000.0, 2000.5], full, ROOM);
            let moved = distance(seen(&last, [5000.0, 2000.5], full), start);
            // Fitted again, or where it was, on whole pixels.
            match level {
                Level::Fit => assert_eq!(last.place(full, ROOM), at(level).place(full, ROOM)),
                _ => assert!(moved < 0.75, "{level:?}: {moved}"),
            }
        }
    }

    #[test]
    fn test_let_go_stops_at_the_edges_of_the_photo() {
        let mut zoom = at(Level::Full);
        // The corner of the photo in the middle of the area.
        let anchor = Anchor {
            scale: 1.0,
            from_middle: [0.0; 2],
        };
        let held = zoom.held_by(anchor, [0.0; 2]);
        assert_eq!(held.place(FULL, ROOM).corner, (751, 500));
        zoom.let_go(anchor, [0.0; 2], FULL, ROOM);
        assert_eq!(zoom.place(FULL, ROOM).corner, (0, 0));
    }

    /// Where the photo is at this level, seen from its middle.
    fn at_level_place(level: Level) -> Place {
        at(level).place(FULL, ROOM)
    }

    #[test]
    fn test_view_is_the_visible_part_in_pixels_to_calculate() {
        for (level, expected) in [
            (Level::Fit, (ROOM, [0, 0, 1500, 1000])),
            (Level::Half, ((3000, 2000), [749, 500, 1501, 1000])),
            (Level::Full, (FULL, [2249, 1500, 1501, 1000])),
            // The pixels at the edges are only partly visible.
            (Level::Double, (FULL, [2624, 1750, 751, 500])),
            (Level::Quadruple, (FULL, [2812, 1875, 376, 250])),
        ] {
            let (size, part) = expected;
            let size = if level == Level::Fit {
                (1500, 1000)
            } else {
                size
            };
            assert_eq!(visible(&at(level), FULL, ROOM), Some((size, part)));
        }
        assert_eq!(visible(&at(Level::Full), FULL, (0, 500)), None);
        // One side fits, and the other does not.
        let found = visible(&at(Level::Full), (1000, 4001), ROOM);
        assert_eq!(found, Some(((1000, 4001), [0, 1500, 1000, 1000])));
    }

    #[test]
    fn test_move_by_follows_the_pointer_and_stops_at_the_photo_s_edges() {
        let mut zoom = at(Level::Full);
        let start = zoom.place(FULL, ROOM).corner;
        zoom.move_by((-10.0, 25.0), FULL, ROOM);
        assert_eq!(zoom.place(FULL, ROOM).corner, (start.0 - 10, start.1 + 25));
        // Small movements add up.
        for _ in 0..40 {
            zoom.move_by((0.25, -0.25), FULL, ROOM);
        }
        assert_eq!(zoom.place(FULL, ROOM).corner, (start.0, start.1 + 15));
        zoom.move_by((1e6, 1e6), FULL, ROOM);
        assert_eq!(zoom.place(FULL, ROOM).corner, (0, 0));
        // Nothing was saved up beyond the edge.
        zoom.move_by((-3.0, 0.0), FULL, ROOM);
        assert_eq!(zoom.place(FULL, ROOM).corner, (-3, 0));
        zoom.move_by((-1e6, -1e6), FULL, ROOM);
        assert_eq!(zoom.place(FULL, ROOM).corner, (1501 - 6000, 1000 - 4000));
        // A side that fits stays in the middle.
        let narrow = (1000, 4000);
        assert!(zoom.can_move(narrow, ROOM) && !zoom.can_move((1501, 1000), ROOM));
        zoom.move_by((300.0, 1e6), narrow, ROOM);
        assert_eq!(zoom.place(narrow, ROOM).corner, (251, 0));
        let mut fitted = at(Level::Fit);
        assert!(!fitted.can_move(FULL, ROOM));
        fitted.move_by((50.0, 50.0), FULL, ROOM);
        assert_eq!(fitted, Zoom::default());
    }

    #[test]
    fn test_place_stays_valid_in_an_area_of_any_size() {
        for level in Level::ALL {
            for movement in [(0.0, 0.0), (1e6, 1e6), (-1e6, 700.0)] {
                let mut zoom = at(level);
                zoom.move_by(movement, FULL, ROOM);
                for room in [(1, 1), (37, 2000), (2999, 1501), (6001, 3999), (8190, 8190)] {
                    let Place { corner, size } = zoom.place(FULL, room);
                    for (corner, side, room) in
                        [(corner.0, size.0, room.0), (corner.1, size.1, room.1)]
                    {
                        let (side, room) = (i64::from(side), i64::from(room));
                        let gap = (room - side).max(0);
                        // Either there is no gap at all, or the same one on both sides.
                        assert!(corner <= (gap + 1) / 2, "{level:?}, {room}: {corner}");
                        assert!(corner + side >= room - (gap + 1) / 2, "{level:?}, {room}");
                    }
                    // Both sides of the wipe together have all that is visible, wherever the line is.
                    let Some(whole) = zoom.view(FULL, room, None) else {
                        panic!("nothing is visible");
                    };
                    assert_eq!((whole.left, whole.right), (None, whole.part));
                    for line in [0, 1, i64::from(room.0) / 3, i64::from(room.0)] {
                        let view = zoom.view(FULL, room, Some(line));
                        let sides = view.and_then(|view| Some((view.left?, view.right)));
                        let Some((left, right)) = sides else {
                            panic!("a side has nothing");
                        };
                        assert_eq!(left.left, whole.part.left);
                        assert_eq!(right.right(), whole.part.right());
                        assert!(left.right() >= right.left, "{level:?}, {room:?}, {line}");
                        // At most the two columns that an edge can cut through, and the one that a side has at least.
                        assert!(
                            left.right() - right.left <= 2,
                            "{level:?}, {room:?}, {line}"
                        );
                        for side in [left, right] {
                            assert_eq!(
                                (side.top, side.height),
                                (whole.part.top, whole.part.height)
                            );
                        }
                    }
                }
                // The window goes back to its size, and the view to its place.
                let mut same = at(level);
                same.move_by(movement, FULL, ROOM);
                assert_eq!(zoom, same);
            }
        }
    }

    #[test]
    fn test_zoom_to_keeps_the_middle_in_place() {
        // The photo's pixel in the middle of the area.
        let middle = |zoom: &Zoom| {
            let Place { corner, size } = zoom.place(FULL, ROOM);
            let scale = f64::from(FULL.0) / f64::from(size.0);
            (
                (750.5 - corner.0 as f64) * scale,
                (500.0 - corner.1 as f64) * scale,
            )
        };
        let mut zoom = at(Level::Full);
        zoom.move_by((-431.0, 77.0), FULL, ROOM);
        let before = middle(&zoom);
        for level in [Level::Quadruple, Level::Double, Level::Half, Level::Full] {
            zoom.zoom_to(level, FULL, ROOM);
            let after = middle(&zoom);
            assert!((after.0 - before.0).abs() <= 1.0, "{after:?}, {before:?}");
            assert!((after.1 - before.1).abs() <= 1.0, "{after:?}, {before:?}");
        }
        // At an edge, what is shown counts, and not what was asked for.
        zoom.move_by((1e6, 0.0), FULL, ROOM);
        zoom.zoom_to(Level::Quadruple, FULL, ROOM);
        assert!((middle(&zoom).0 - 750.5).abs() <= 1.0);
    }

    #[test]
    fn test_step_goes_to_the_next_level_that_looks_different() {
        let steps = |start, is_in, full, room| {
            let mut zoom = Zoom::default();
            zoom.zoom_to(start, full, room);
            let steps = (0..5).map(|_| {
                zoom.step(is_in, full, room);
                zoom.level()
            });
            steps.collect::<Vec<Level>>()
        };
        use Level::{Double, Fit, Full, Half, Quadruple};
        let top = [Half, Full, Double, Quadruple, Quadruple];
        assert_eq!(steps(Fit, true, FULL, ROOM), top);
        let down = [Double, Full, Half, Fit, Fit];
        assert_eq!(steps(Quadruple, false, FULL, ROOM), down);
        // The photo fits at 75%, which lies between two levels.
        let room = (4500, 3000);
        assert_eq!(steps(Half, true, FULL, room)[..3], [Fit, Full, Double]);
        assert_eq!(steps(Full, false, FULL, room)[..3], [Fit, Half, Half]);
        // At exactly 50%, and at 100%.
        assert_eq!(steps(Fit, true, FULL, (3000, 2000))[0], Full);
        assert_eq!(steps(Full, false, FULL, (3000, 2000))[..2], [Fit, Fit]);
        assert_eq!(steps(Double, false, FULL, (8000, 8000))[..2], [Fit, Half]);
    }

    #[test]
    fn test_physical_room_counts_whole_pixels() {
        assert_eq!(physical_room((100.0, 50.5), 2.0), (200, 101));
        assert_eq!(physical_room((100.3, 33.333_332), 1.5), (150, 50));
        assert_eq!(physical_room((9000.0, 0.0), 1.0), (8190, 0));
    }
}
