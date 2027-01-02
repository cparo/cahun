//! What a compose edit becomes when the photo is turned around a pivot, which is a place in the photo.
//!
//! The pivot and the frame both stay where they are seen, so the center of the placed frame moves over the photo, on a circle around
//! the pivot. The frame that is stored is the one that was placed, and never one that was shifted or shrunk to fit. So turning back
//! around the same pivot gives the same frame, and its whole size is back once the angle allows it.

use super::Placing;
use crate::compose::{Compose, Placed};
use crate::error::EditError;
use crate::frame::Frame;
use crate::turning::Angle;

/// A frame as shot is centered as closely as whole pixels allow in a turned photo. So a pivot that is at most this far from the middle, in
/// pixels, is its center.
const CENTERED: f64 = 3.0;

/// A center that is closer than this to half a pixel, in pixels, is put there, since only rounding took it away. Where a frame is as close to
/// one pixel as to the next, it could otherwise come back beside its place.
const ROUNDING: f64 = 1e-6;

/// Closer to the pivot than this, the pointer has no direction. It is far less than a pixel of the screen.
const NO_DIRECTION: f64 = 1e-3;

impl Placing {
    /// The place in the photo that the middle of the frame shows. That is where a pivot starts.
    pub fn middle(&self) -> [f64; 2] {
        Placed::like(&self.frame()).center()
    }

    /// The closest place in the photo to this one that the edit receives. A pivot beside that would hold nothing in place.
    pub fn nearest(&self, place: [f64; 2]) -> [f64; 2] {
        let (pose, part) = (self.before.pose(), self.before.part());
        let [x, y] = pose.from_photo(place);
        let inside = [
            x.clamp(part.left as f64, part.right() as f64),
            y.clamp(part.top as f64, part.bottom() as f64),
        ];
        if inside == [x, y] {
            place
        } else {
            pose.to_photo(inside)
        }
    }

    /// The edit with another angle in degrees, after turning the photo around this place of it. The frame stays where it is seen, except
    /// where it must shrink or shift to stay inside the photo.
    ///
    /// A frame as shot stays unplaced if it is turned around its center, as it then lies in the middle whatever the angle is.
    ///
    /// # Errors
    ///
    /// When the angle is out of range.
    pub fn turned_around(&self, pivot: [f64; 2], angle: f32) -> Result<Compose, EditError> {
        let edit = self.with_angle(angle)?;
        if angle == self.edit.angle() || (edit.placed().is_none() && self.is_middle(pivot)) {
            return Ok(edit);
        }
        let placed = self.base();
        let [x, y] = placed.center();
        let (before, after) = (Angle::of(self.edit.angle()), Angle::of(angle));
        let seen = before.turn([x - pivot[0], y - pivot[1]]);
        let [across, down] = after.turn_back(seen);
        let center = [pivot[0] + across, pivot[1] + down].map(without_rounding);
        Ok(edit.with_placed(Some(Placed::at(center, placed.size()))))
    }

    /// The same after the pointer went from one place to another, which turns the photo by the angle between them as seen from the pivot.
    /// Both are counted from the pivot to the right and down, in any unit. `None` if the pointer is on the pivot, where it has no
    /// direction.
    pub fn turned_by(&self, pivot: [f64; 2], from: [f64; 2], to: [f64; 2]) -> Option<Compose> {
        if [from, to].iter().any(|[x, y]| x.hypot(*y) < NO_DIRECTION) {
            return None;
        }
        let across = from[0] * to[0] + from[1] * to[1];
        let down = from[0] * to[1] - from[1] * to[0];
        // This is what the user asks for, which the edit keeps. So it does no harm if another system rounds it otherwise.
        let angle = self.angle_after(down.atan2(across).to_degrees());
        self.turned_around(pivot, angle).ok()
    }

    /// The frame that is seen in a picture with the frame `shown`, as [`frame_in`](Self::frame_in) gives it, if the photo is being turned
    /// around this pivot. At the angle of that picture, the frame lay elsewhere over the photo.
    pub fn frame_around(&self, pivot: [f64; 2], shown: &Frame) -> Option<Frame> {
        self.frame_for(shown, |angle| self.turned_around(pivot, angle))
    }

    /// Whether this place is the middle of what the edit receives.
    fn is_middle(&self, place: [f64; 2]) -> bool {
        let part = self.before.part();
        let [x, y] = self.before.pose().from_photo(place);
        let across = x - (part.left as f64 + part.width as f64 / 2.0);
        let down = y - (part.top as f64 + part.height as f64 / 2.0);
        across.hypot(down) <= CENTERED
    }
}

fn without_rounding(at: f64) -> f64 {
    let half = (2.0 * at).round() / 2.0;
    if (at - half).abs() < ROUNDING {
        half
    } else {
        at
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Dice, PHOTO, Tested, alone, framing, is_inside, placed};
    use super::*;
    use crate::compose::Ratio;
    use crate::edit::{Edit, EditChain, EditKind};

    /// A place this many degrees to the right of straight up, as seen from the pivot.
    fn at(degrees: f64, far: f64) -> [f64; 2] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [far * sin, -far * cos]
    }

    /// Where the middle of the frame is seen from the pivot.
    fn seen_from(pivot: [f64; 2], placing: &Placing) -> [f64; 2] {
        let pose = *placing.frame().pose();
        let ([x, y], [u, v]) = (pose.from_photo(placing.middle()), pose.from_photo(pivot));
        [x - u, y - v]
    }

    #[test]
    fn test_turned_by_turns_by_the_angle_between_two_directions() -> Tested {
        for (start, from, to, expected) in [
            (0.0, 90.0, 100.0, 10.0),
            (0.0, 90.0, 80.0, -10.0),
            (0.0, 0.0, 0.5, 0.5),
            // Across the direction in which an angle changes its sign, below and above the pivot and to both sides.
            (0.0, 179.0, 183.5, 4.5),
            (0.0, -89.0, -92.25, -3.25),
            (3.0, 1.0, -1.0, 1.0),
            (3.0, 271.0, 269.0, 1.0),
            // Across half a turn of the photo.
            (175.0, 20.0, 40.0, -165.0),
            (-175.0, 20.0, 0.0, 165.0),
            (-180.0, 20.0, 19.0, 179.0),
            (180.0, 20.0, 21.0, -179.0),
            (10.0, 0.0, 179.0, -171.0),
        ] {
            let edit = placed([3000.0, 2000.0], [600.0, 400.0])?.with_angle(start)?;
            let placing = alone(edit, PHOTO)?;
            // How far away the pointer is does not count.
            for (one, other) in [(200.0, 200.0), (129.0, 2000.0), (700.0, 3.0)] {
                let turned = placing.turned_by([2000.0, 1500.0], at(from, one), at(to, other));
                let angle = turned.ok_or("no angle")?.angle();
                assert!((angle - expected).abs() < 1e-4, "{start}, {from}: {angle}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_turned_by_gives_the_same_edit_where_the_pointer_was_pressed() -> Tested {
        let waiting = Compose::new(1, Ratio::Free, crate::compose::Guide::None)?;
        for edit in [
            Compose::default(),
            waiting,
            placed([2900.3, 2000.7], [601.0, 400.0])?.with_angle(33.3)?,
        ] {
            let placing = alone(edit, PHOTO)?;
            let pivot = [700.0, 900.0];
            let same = placing.turned_by(pivot, at(40.0, 300.0), at(40.0, 150.0));
            assert_eq!(same, Some(edit));
            // On the pivot, the pointer has no direction.
            assert_eq!(placing.turned_by(pivot, at(40.0, 300.0), [0.0; 2]), None);
            assert_eq!(placing.turned_by(pivot, [0.0; 2], at(40.0, 300.0)), None);
        }
        Ok(())
    }

    #[test]
    fn test_turned_around_keeps_the_frame_where_it_is_seen() -> Tested {
        let edit = placed([3200.0, 2100.0], [600.0, 400.0])?.with_angle(4.0)?;
        let start = alone(edit, PHOTO)?;
        for pivot in [[3200.0, 2100.0], [2600.0, 1900.0], [3900.0, 2300.0]] {
            let before = seen_from(pivot, &start);
            for angle in [-31.0, 3.9, 4.1, 9.0, 88.0, 179.0] {
                let now = start.with(start.turned_around(pivot, angle)?);
                let after = seen_from(pivot, &now);
                let moved = (after[0] - before[0]).hypot(after[1] - before[1]);
                // The frame is on whole pixels.
                assert!(moved <= 1.0, "{pivot:?}, {angle}: {moved}");
                assert_eq!(now.frame().size(), (600, 400));
            }
        }
        Ok(())
    }

    #[test]
    fn test_turned_around_and_back_gives_the_same_frame() -> Tested {
        let mut dice = Dice(128);
        for series in 0..200 {
            let photo = [PHOTO, (4000, 6000), (301, 200)][series % 3];
            let (width, height) = (photo.0 as f64, photo.1 as f64);
            // On whole and half pixels, as dragging places it, or anywhere, as a ratio does.
            let places = [1.0, 2.0, 1000.0][series % 3];
            let mut side = |to: f64| (dice.between(0.05, 1.3) * to * places).round() / places;
            let (center, size) = ([side(width), side(height)], [side(width), side(height)]);
            let mut edit = placed(center, size)?;
            if series % 4 == 0 {
                edit = Compose::default();
            }
            let first = (dice.between(-180.0, 180.0) * 10.0) as i32 as f32 / 10.0;
            let start = alone(edit.with_angle(first)?, photo)?;
            let pivot = if series % 4 == 0 {
                start.middle()
            } else {
                [dice.between(0.0, width), dice.between(0.0, height)]
            };
            let mut now = start;
            for _ in 0..30 {
                let angle = dice.between(-180.0, 180.0) as f32;
                now = now.with(now.turned_around(pivot, angle)?);
                assert!(is_inside(&now));
            }
            let back = now.with(now.turned_around(pivot, first)?);
            assert_eq!(back.frame(), start.frame(), "{start:?}");
            if places < 1000.0 {
                assert_eq!(back.edit(), start.edit());
            }
        }
        Ok(())
    }

    #[test]
    fn test_turned_around_gives_the_size_back_with_the_angle() -> Tested {
        // No frame of this size fits in a turned photo, so what is seen is smaller.
        let start = alone(placed([3000.0, 2000.0], [6000.0, 4000.0])?, PHOTO)?;
        let turned = start.with(start.turned_around([500.0, 700.0], 7.25)?);
        assert!(turned.frame().size().0 < 5500 && is_inside(&turned));
        // The slider alone leaves the stored frame as it is.
        let back = turned.with(turned.with_angle(0.0)?);
        assert_eq!(back.edit().placed(), turned.edit().placed());
        assert_eq!(back.frame(), start.frame());
        Ok(())
    }

    #[test]
    fn test_a_frame_as_shot_is_placed_only_by_another_pivot_than_its_center() -> Tested {
        for (photo, first) in [(PHOTO, 0.0), ((4001, 6001), -12.3), (PHOTO, 45.0)] {
            let start = alone(Compose::default().with_angle(first)?, photo)?;
            let turned = start.turned_around(start.middle(), 20.0)?;
            assert_eq!(turned, start.with_angle(20.0)?);
            assert_eq!(turned.placed(), None);
            let turned = start.turned_around([1000.0, 1000.0], 20.0)?;
            // It has the size that it has without an angle.
            let (width, height) = alone(Compose::default(), photo)?.frame().size();
            let size = turned.placed().ok_or("not placed")?.size();
            assert_eq!(size, [width as f64, height as f64]);
        }
        Ok(())
    }

    #[test]
    fn test_nearest_stays_within_what_the_edit_receives() -> Tested {
        let chain = EditChain {
            edits: vec![
                Edit::new(EditKind::Compose(
                    placed([3000.0, 2000.0], [2000.0, 1000.0])?.with_angle(30.0)?,
                )),
                Edit::new(EditKind::Compose(Compose::default())),
            ],
        };
        let second = Placing::new(&chain, 1, &framing(PHOTO)).ok_or("no compose edit")?;
        for place in [[3000.0, 2000.0], [3321.25, 2100.125]] {
            assert_eq!(second.nearest(place), place);
        }
        let pose = second.before.pose();
        let [x, y] = pose.from_photo(second.nearest([1e7, 2000.0]));
        let part = second.before.part();
        assert!((x - part.right() as f64).abs() < 1e-6);
        assert!((part.top as f64 - 1e-6..=part.bottom() as f64 + 1e-6).contains(&y));
        // Turning around a place there keeps the frame inside too.
        let corner = second.nearest([1e7, 2000.0]);
        for angle in [-170.0, 1.0, 62.0] {
            assert!(is_inside(
                &second.with(second.turned_around(corner, angle)?)
            ));
        }
        Ok(())
    }

    #[test]
    fn test_frame_around_is_the_frame_at_the_angle_of_the_picture() -> Tested {
        let edit = placed([1500.0, 1200.0], [900.0, 600.0])?;
        let (start, pivot) = (alone(edit, PHOTO)?, [2500.0, 1900.0]);
        let now = start.with(start.turned_around(pivot, 12.0)?);
        for earlier in [0.0, 4.5, 11.9, 12.0] {
            let then = start.with(start.turned_around(pivot, earlier)?);
            let shown = crate::fitting::opened(&start.before, earlier);
            assert_eq!(now.frame_around(pivot, &shown), Some(then.frame()));
        }
        // Without the pivot, the frame would lie where the newest one is over the photo.
        let shown = crate::fitting::opened(&start.before, 0.0);
        assert_ne!(now.frame_in(&shown), Some(start.frame()));
        Ok(())
    }
}
