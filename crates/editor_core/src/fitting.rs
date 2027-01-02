//! Where a compose edit puts its frame.
//!
//! The rule belongs to version 1 of the edit: after a release, changing it needs a new version.
//!
//! 1. The image that the edit receives is turned by the edit's angle. The frame it received turns with it, and the new one must
//!    lie inside that, with all four corners.
//! 2. **Shifting goes before shrinking.** If the placed frame fits somewhere at its own size, it keeps that, and its center moves
//!    by the shortest way to where it fits.
//! 3. Only if it fits nowhere does it shrink, to the largest size of its ratio that does. Its center then moves as little as it can too.
//! 4. Then it goes on whole pixels: the longer side is a whole number, the other is rounded to the nearest, and is at least 1. The
//!    corner goes to the nearest pixel where all of it is still inside, and if two are as near, to the upper or left one. The size
//!    is the largest for which there is one within about two pixels.
//! 5. A frame that was not placed is the largest of its ratio around the middle of the one received. The ratio as shot belongs to the
//!    photo, and so it lies on its side once the photo is turned by more than 45° to that side.
//! 6. If not a single pixel fits, since the frame received is only a few pixels wide or high, the edit changes nothing.
//!
//! So a small change of the angle moves the frame a little only, and nothing of it has to be remembered to undo it.

use crate::compose::Placed;
use crate::frame::{Frame, Framing};
use crate::part::Part;
use crate::sensor::AspectRatio;
use crate::turning::{Angle, Pose, Turning};

/// How far from the edge a corner must be, in pixels, so that rounding cannot take it across.
const ROUNDING: f64 = 1e-9;

/// A center further away than this, in pixels, is as good as one here. It keeps the numbers finite.
const FAR: f64 = 1e9;

/// Two places that are closer than this, in pixels, count as the same where a frame is only shown.
const CLOSE: f64 = 1e-6;

/// The frame after turning the image by this many degrees, in a photo with this framing that has the frame `before`. Without
/// a placed one, it has the ratio as shot.
pub(crate) fn fitted(
    framing: &Framing,
    before: &Frame,
    degrees: f32,
    placed: Option<&Placed>,
) -> Frame {
    match placed {
        Some(placed) => {
            let (pose, turning) = turned(before, Angle::of(degrees));
            let area = Area::new(&turning, before.part());
            let part = area.largest(&Wanted::placed(placed, before));
            part.map_or(*before, |part| Frame::new(pose, part))
        }
        None => {
            let ratio = framing.ratio_as_shot();
            let (pose, _) = turned(before, Angle::of(degrees));
            let is_across = pose.is_across();
            let ratio = if is_across { ratio.swapped() } else { ratio };
            largest(before, degrees, ratio)
        }
    }
}

/// How the photo lies in the image that had the frame `before` once that is turned by this angle, and how that turns it.
pub(crate) fn turned(before: &Frame, angle: Angle) -> (Pose, Turning) {
    let pose = before.pose().turned(&angle);
    (pose, Turning::new(angle, before.pose(), &pose))
}

/// The largest frame with this ratio, as it is seen, around the middle of the frame `before`, after turning the image by this
/// many degrees.
pub(crate) fn largest(before: &Frame, degrees: f32, ratio: AspectRatio) -> Frame {
    let angle = Angle::of(degrees);
    let (pose, turning) = turned(before, angle);
    if let Some(turn) = angle.quarters {
        // The same calculation in whole numbers.
        let (_, area) = before
            .part()
            .before_turn(turn.reversed(), before.pose().size());
        let part = ratio.largest_in(area.size());
        return Frame::new(pose, part.moved((area.left, area.top)));
    }
    let sides = (f64::from(ratio.width), f64::from(ratio.height));
    let area = Area::new(&turning, before.part());
    let part = area.largest(&Wanted::largest(sides, before.part()));
    part.map_or(*before, |part| Frame::new(pose, part))
}

/// What the frame `before` takes up after turning the image by this many degrees: the smallest rectangle that holds all of it.
pub(crate) fn opened(before: &Frame, degrees: f32) -> Frame {
    let (pose, turning) = turned(before, Angle::of(degrees));
    let corners = before.part().corners();
    let corners = corners.map(|corner| turning.place_after(corner));
    let line = |axis: usize, side: usize| {
        let places = corners.iter().map(|corner| corner[axis]);
        let (low, high) = places.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), at| {
            (low.min(at), high.max(at))
        });
        // Rounding must not add a row of pixels beside the photo.
        let start = (low + CLOSE).floor().max(0.0) as usize;
        let end = ((high - CLOSE).ceil() as usize).clamp(start + 1, side.max(start + 1));
        (start, end - start)
    };
    let (width, height) = pose.size();
    let ((left, width), (top, height)) = (line(0, width), line(1, height));
    let part = Part {
        left,
        top,
        width,
        height,
    };
    Frame::open(pose, part, degrees)
}

/// The frame to come as close to as possible.
struct Wanted {
    /// Whether the width is the longer side.
    is_wide: bool,
    /// The shorter side divided by the longer.
    ratio: f64,
    /// The most that the longer side may have.
    most: f64,
    /// Its center, in the image before the turn.
    center: [f64; 2],
}

impl Wanted {
    fn placed(placed: &Placed, before: &Frame) -> Self {
        let [width, height] = placed.size();
        let center = placed.center().map(|place| place.clamp(-FAR, FAR));
        Self {
            most: width.max(height).round().max(1.0),
            ..Self::new((width, height), before.pose().from_photo(center))
        }
    }

    fn largest(sides: (f64, f64), area: Part) -> Self {
        let center = [
            area.left as f64 + area.width as f64 / 2.0,
            area.top as f64 + area.height as f64 / 2.0,
        ];
        Self::new(sides, center)
    }

    fn new((width, height): (f64, f64), center: [f64; 2]) -> Self {
        Self {
            is_wide: width >= height,
            ratio: width.min(height) / width.max(height),
            most: f64::INFINITY,
            center,
        }
    }

    /// The width and height on whole pixels, with this longer side.
    fn size(&self, longer: u64) -> (f64, f64) {
        let longer = longer as f64;
        let shorter = (longer * self.ratio).round().max(1.0);
        if self.is_wide {
            (longer, shorter)
        } else {
            (shorter, longer)
        }
    }
}

/// Where the new frame must lie: the frame before, which is turned.
pub(crate) struct Area<'a> {
    turning: &'a Turning,
    /// How far apart its edges are, and where the first lies, across and down the image before.
    edges: [(f64, f64); 2],
    /// The cosine and sine of the angle, without their signs.
    cos: f64,
    sin: f64,
    rounding: f64,
}

impl<'a> Area<'a> {
    pub(crate) fn new(turning: &'a Turning, before: Part) -> Self {
        let angle = turning.angle();
        Self {
            turning,
            edges: [
                (before.left as f64, before.right() as f64),
                (before.top as f64, before.bottom() as f64),
            ],
            cos: angle.cos.abs(),
            sin: angle.sin.abs(),
            // At whole quarter turns, all numbers here are whole or halves, and so exact.
            rounding: if angle.quarters.is_some() {
                0.0
            } else {
                ROUNDING
            },
        }
    }

    /// The largest frame like this that lies in the area, as close as it can be. `None` if no pixel does.
    fn largest(&self, wanted: &Wanted) -> Option<Part> {
        // How much the longer and the shorter side take up across the area, and then down it.
        let shares = if wanted.is_wide {
            [(self.cos, self.sin), (self.sin, self.cos)]
        } else {
            [(self.sin, self.cos), (self.cos, self.sin)]
        };
        // None can be longer than this, even if its shorter side was rounded down.
        let bounds = self.edges.iter().zip(shares);
        let bounds = bounds.map(|((start, end), (longer, shorter))| {
            (end - start + 0.5 * shorter) / (longer + wanted.ratio * shorter)
        });
        let bound = bounds.fold(wanted.most, f64::min);
        let most = (bound.floor() as u64).max(1);
        if let Some(part) = self.place(wanted, most) {
            return Some(part);
        }
        // Whole pixels cost a little more. So this halves the range of sizes until the next larger one does not fit.
        let (mut fits, mut too_long) = ((0, None), most);
        while too_long - fits.0 > 1 {
            let middle = fits.0 + (too_long - fits.0) / 2;
            match self.place(wanted, middle) {
                Some(part) => fits = (middle, Some(part)),
                None => too_long = middle,
            }
        }
        fits.1
    }

    /// Where the center of a frame with this width and height may be in the image before, across and down it. `None` if it
    /// does not fit.
    fn allowed(&self, (width, height): (f64, f64)) -> Option<[(f64, f64); 2]> {
        let taken = [
            width * self.cos + height * self.sin,
            width * self.sin + height * self.cos,
        ];
        let mut allowed = [(0.0, 0.0); 2];
        for ((allowed, (start, end)), taken) in allowed.iter_mut().zip(self.edges).zip(taken) {
            let inside = taken / 2.0 + self.rounding;
            *allowed = (start + inside, end - inside);
            if allowed.0 > allowed.1 {
                return None;
            }
        }
        Some(allowed)
    }

    /// Whether the frame with this corner, width and height lies in the area.
    pub(crate) fn holds(&self, [left, top]: [f64; 2], (width, height): (f64, f64)) -> bool {
        let Some(allowed) = self.allowed((width, height)) else {
            return false;
        };
        let center = [left + width / 2.0, top + height / 2.0];
        let center = self.turning.place_before(center);
        let is_allowed = |(at, (start, end)): (f64, (f64, f64))| (start..=end).contains(&at);
        center.into_iter().zip(allowed).all(is_allowed)
    }

    /// The frame with this longer side, as close to its place as it can be. `None` if it does not fit.
    fn place(&self, wanted: &Wanted, longer: u64) -> Option<Part> {
        let (width, height) = wanted.size(longer);
        let allowed = self.allowed((width, height))?;
        let mut center = wanted.center;
        for (center, (start, end)) in center.iter_mut().zip(allowed) {
            *center = center.clamp(start, end);
        }
        let [x, y] = self.turning.place_after(center);
        let corner = [x - width / 2.0, y - height / 2.0];
        // Where the area's own corner is the closest place, the next pixel inside can be this far away.
        const STEPS: [f64; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];
        let near = |place: f64| STEPS.map(|step| place.floor() + step);
        let rows = near(corner[1]).into_iter();
        let mut corners: Vec<[f64; 2]> = rows
            .flat_map(|top| near(corner[0]).map(|left| [left, top]))
            .collect();
        let distance = |[left, top]: &[f64; 2]| {
            let (across, down) = (left - corner[0], top - corner[1]);
            across * across + down * down
        };
        // Of two that are as near, the first stays first.
        corners.sort_by(|one, other| distance(one).total_cmp(&distance(other)));
        let fits = |corner: &[f64; 2]| self.holds(*corner, (width, height));
        let [left, top] = corners.into_iter().find(fits)?;
        Some(Part {
            left: left as usize,
            top: top as usize,
            width: width as usize,
            height: height as usize,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    const PHOTO: (usize, usize) = (6000, 4000);

    fn framing(width: u32, height: u32) -> Framing {
        Framing::new(PHOTO, AspectRatio { width, height })
    }

    fn fit(
        before: &Frame,
        degrees: f32,
        center: [f64; 2],
        size: [f64; 2],
    ) -> Result<Frame, Box<dyn Error>> {
        let placed = Placed::new(center, size)?;
        Ok(fitted(&framing(3, 2), before, degrees, Some(&placed)))
    }

    /// Where the corners of this frame are in the image that has the frame `before`.
    fn corners(frame: &Frame, before: &Frame) -> [[f64; 2]; 4] {
        let part = frame.part();
        let (left, right) = (part.left as f64, part.right() as f64);
        let (top, bottom) = (part.top as f64, part.bottom() as f64);
        [[left, top], [right, top], [left, bottom], [right, bottom]]
            .map(|corner| before.pose().from_photo(frame.pose().to_photo(corner)))
    }

    fn is_inside(frame: &Frame, before: &Frame) -> bool {
        let area = before.part();
        let across = area.left as f64 - 1e-7..=area.right() as f64 + 1e-7;
        let down = area.top as f64 - 1e-7..=area.bottom() as f64 + 1e-7;
        let mut corners = corners(frame, before).into_iter();
        corners.all(|[x, y]| across.contains(&x) && down.contains(&y))
    }

    /// The center of a frame in the photo.
    fn center(frame: &Frame) -> [f64; 2] {
        let part = frame.part();
        let x = part.left as f64 + part.width as f64 / 2.0;
        let y = part.top as f64 + part.height as f64 / 2.0;
        frame.pose().to_photo([x, y])
    }

    #[test]
    fn test_placed_frame_is_kept_where_it_fits() -> Result<(), Box<dyn Error>> {
        let whole = Frame::whole(PHOTO);
        for (center, size, expected) in [
            ([3000.0, 2000.0], [600.0, 400.0], (2700, 1800, 600, 400)),
            ([3000.0, 2000.0], [6000.0, 4000.0], (0, 0, 6000, 4000)),
            // Odd sizes, and places between pixels.
            ([10.5, 10.0], [21.0, 20.0], (0, 0, 21, 20)),
            ([11.0, 10.0], [21.0, 20.0], (0, 0, 21, 20)),
            ([11.2, 10.0], [21.3, 20.4], (1, 0, 21, 20)),
            // Shifted, not made smaller.
            ([0.0, 9000.0], [600.0, 400.0], (0, 3600, 600, 400)),
            ([-1e300, 1e300], [3.0, 400.0], (0, 3600, 3, 400)),
            // Too large.
            ([3000.0, 2000.0], [7000.0, 4000.0], (0, 285, 6000, 3429)),
            ([100.0, 2000.0], [5000.0, 5000.0], (0, 0, 4000, 4000)),
            (
                [3000.0, 2000.0],
                [f64::MAX, f64::MAX],
                (1000, 0, 4000, 4000),
            ),
            ([3000.0, 2000.0], [1e300, 1e-300], (0, 1999, 6000, 1)),
            ([3000.5, 2000.5], [1e-300, 1e-300], (3000, 2000, 1, 1)),
        ] {
            let found = fit(&whole, 0.0, center, size)?.part();
            let (left, top, width, height) = expected;
            let expected = Part {
                left,
                top,
                width,
                height,
            };
            assert_eq!(found, expected, "{center:?}, {size:?}");
        }
        Ok(())
    }

    #[test]
    fn test_frames_stay_inside_and_keep_their_ratio_at_any_angle() -> Result<(), Box<dyn Error>> {
        let whole = Frame::whole(PHOTO);
        let cut = fit(&whole, 20.0, [2500.0, 1800.0], [2000.0, 1500.0])?;
        let sizes = [
            [6000.0, 4000.0],
            [4000.0, 6000.0],
            [1234.0, 777.0],
            [9000.0, 90.0],
            [3.0, 2.0],
            [50.0, 5000.0],
            [1.0, 1.0],
        ];
        let centers = [[3000.0, 2000.0], [0.0, 0.0], [5990.0, 10.0], [-1e9, 7000.0]];
        for before in [whole, cut] {
            for step in -36..=36 {
                for extra in [0.0, 0.01, 2.37] {
                    let degrees = (step as f32 * 5.0 + extra).min(180.0);
                    for size in sizes {
                        for center in centers {
                            let frame = fit(&before, degrees, center, size)?;
                            let words = format!("{degrees}, {size:?}, {center:?}: {frame:?}");
                            assert!(is_inside(&frame, &before), "{words}");
                            let (width, height) = frame.size();
                            let (width, height) = (width as f64, height as f64);
                            assert!(width <= size[0] && height <= size[1], "{words}");
                            let (long, short) = if size[0] > size[1] {
                                (width, height * size[0] / size[1])
                            } else {
                                (height, width * size[1] / size[0])
                            };
                            // The shorter side is right to the nearest pixel, unless that would be none.
                            let pixel = size[0].max(size[1]) / size[0].min(size[1]);
                            assert!((long - short).abs() <= pixel, "{words}");
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_frame_is_not_smaller_than_it_must_be() -> Result<(), Box<dyn Error>> {
        let whole = Frame::whole(PHOTO);
        for step in 1..180 {
            let degrees = step as f32;
            let radians = f64::from(degrees).to_radians();
            let (sin, cos) = (radians.sin().abs(), radians.cos().abs());
            // How large a 3:2 frame can be by plain geometry.
            let most = (6000.0 / (cos + sin / 1.5)).min(4000.0 / (sin + cos / 1.5));
            let frame = fit(&whole, degrees, [3000.0, 2000.0], [6000.0, 4000.0])?;
            let width = frame.size().0 as f64;
            assert!(
                width <= most + 1.0 && width > most - 4.0,
                "{degrees}: {width}, {most}"
            );
            // A smaller one in the middle stays as it is, on the nearest pixel.
            let frame = fit(&whole, degrees, [3010.0, 1990.0], [1500.0, 1000.0])?;
            assert_eq!(frame.size(), (1500, 1000), "{degrees}");
            let [x, y] = center(&frame);
            assert!((x - 3010.0).hypot(y - 1990.0) < 0.75, "{degrees}");
            // One that only has to move does not shrink.
            let frame = fit(&whole, degrees, [0.0, 0.0], [1500.0, 1000.0])?;
            assert_eq!(frame.size(), (1500, 1000), "{degrees}");
        }
        Ok(())
    }

    #[test]
    fn test_small_steps_of_the_angle_move_the_frame_a_little() -> Result<(), Box<dyn Error>> {
        let whole = Frame::whole(PHOTO);
        let at = |degrees| fit(&whole, degrees, [4200.0, 1500.0], [3000.0, 2400.0]);
        let mut last = at(-180.0)?;
        for step in -1799..=1800 {
            let next = at(step as f32 / 10.0)?;
            let ([x, y], [u, v]) = (center(&last), center(&next));
            let moved = (x - u).hypot(y - v);
            assert!(moved < 12.0, "{step}: {moved}, {last:?}, {next:?}");
            assert!(last.size().0.abs_diff(next.size().0) < 12, "{step}");
            last = next;
        }
        Ok(())
    }

    #[test]
    fn test_frame_as_shot_is_the_largest_and_turns_with_the_photo() {
        let whole = Frame::whole(PHOTO);
        for (degrees, size) in [
            (0.0, (6000, 3375)),
            (90.0, (3375, 6000)),
            (-90.0, (3375, 6000)),
            (180.0, (6000, 3375)),
        ] {
            let frame = fitted(&framing(16, 9), &whole, degrees, None);
            assert_eq!(frame.size(), size);
            // Doing it again changes nothing.
            assert_eq!(fitted(&framing(16, 9), &frame, 0.0, None), frame);
        }
        for degrees in [1.0, 44.0, 46.0, 89.0, 91.5, 134.0, -100.0] {
            let frame = fitted(&framing(16, 9), &whole, degrees, None);
            assert!(is_inside(&frame, &whole));
            let (width, height) = frame.size();
            let is_across = (45.0..135.0).contains(&degrees.abs());
            assert_eq!(height > width, is_across, "{degrees}");
            let ratio = width.max(height) as f64 / width.min(height) as f64;
            assert!((ratio - 16.0 / 9.0).abs() < 1e-3);
            let [x, y] = center(&frame);
            assert!((x - 3000.0).hypot(y - 2000.0) < 3.0, "{degrees}");
        }
    }

    #[test]
    fn test_an_edit_changes_nothing_where_no_pixel_fits() -> Result<(), Box<dyn Error>> {
        let whole = Frame::whole(PHOTO);
        let tiny = fit(&whole, 0.0, [100.0, 100.0], [300.0, 1.0])?;
        assert_eq!(tiny.size(), (300, 1));
        for degrees in [0.5, 45.0, -170.0] {
            assert_eq!(fit(&tiny, degrees, [0.0, 0.0], [5.0, 5.0])?, tiny);
            assert_eq!(fitted(&framing(3, 2), &tiny, degrees, None), tiny);
        }
        // Whole quarter turns always fit.
        assert_eq!(fitted(&framing(3, 2), &tiny, 90.0, None).size(), (1, 2));
        let pixel = Frame::whole((1, 1));
        let framing = Framing::new(
            (1, 1),
            AspectRatio {
                width: 1,
                height: 1,
            },
        );
        for degrees in [0.0, 1.0, 45.0, 90.0] {
            assert_eq!(fitted(&framing, &pixel, degrees, None).size(), (1, 1));
        }
        Ok(())
    }
}
