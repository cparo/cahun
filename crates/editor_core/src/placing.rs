//! What a compose edit becomes when the user drags its frame, turns the photo or chooses a ratio.
//!
//! An edit has two frames: the one that the user placed, which it stores, and the one that is seen, which `fitting` finds from it.
//!
//! - Dragging starts from the frame that is seen, and stores the one that is then seen.
//! - A ratio, swapping the sides and a quarter turn start from the stored one. So going back and forth between two ratios does not make
//!   the frame smaller each time, although only a smaller one may fit meanwhile.
//! - Another angle leaves the stored one as it is, so that the frame is back with the angle.
//! - Turning the photo around a pivot moves the center of the stored one over the photo (`pivot`).
//!
//! An edit that waits for its frame has a proposal, which counts as the frame that is seen. Whatever changes the edit places it.

use crate::compose::{Compose, Placed, Ratio};
use crate::edit::{EditChain, EditKind};
use crate::error::EditError;
use crate::fitting::{Area, fitted, largest, opened, turned};
use crate::frame::{Frame, Framing};
use crate::part::Part;
use crate::route::Route;
use crate::sensor::AspectRatio;
use crate::turning::{Angle, Pose};

mod pivot;

/// Angles that come from a quarter turn are rounded to this part of a degree, since 95.3 - 90 is not quite 5.3 for a computer.
const ANGLE_PARTS: f64 = 10_000.0;

/// How many sizes are tried to find one that still fits on whole pixels.
const TRIES: u64 = 400;

/// One of the two ends of a frame, across or down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The left or upper one.
    Start,
    /// The right or lower one.
    End,
}

/// What of a frame is dragged: an edge, a corner if it has an end in both directions, or all of the frame if it has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Grip {
    /// The left or the right edge.
    pub across: Option<End>,
    /// The upper or the lower edge.
    pub down: Option<End>,
}

/// A compose edit in its place in the chain of a photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placing {
    framing: Framing,
    /// The frame that the edit receives, in which its own must lie.
    before: Frame,
    edit: Compose,
}

impl Placing {
    /// The compose edit at this place of the chain of a photo with this framing, as if it were enabled. `None` if there is none.
    pub fn new(chain: &EditChain, at: usize, framing: &Framing) -> Option<Self> {
        let EditKind::Compose(edit) = chain.edits.get(at)?.kind else {
            return None;
        };
        let earlier = chain.edits[..at].iter().filter(|edit| edit.enabled);
        let start = Frame::whole(framing.size());
        let route = Route::new(earlier.map(|edit| &edit.kind), framing, start);
        Some(Self {
            framing: *framing,
            before: route.last(),
            edit,
        })
    }

    /// The edit.
    pub fn edit(&self) -> &Compose {
        &self.edit
    }

    /// The framing of the photo.
    pub fn framing(&self) -> &Framing {
        &self.framing
    }

    /// The same place in the chain with this edit.
    pub fn with(self, edit: Compose) -> Self {
        Self { edit, ..self }
    }

    /// Whether the edit waits for the user, so that its frame is only a proposal.
    pub fn is_proposal(&self) -> bool {
        self.edit.is_waiting()
    }

    /// The frame that is seen: the one that the edit sets, or the proposal. That is the largest one of its ratio in the middle.
    pub fn frame(&self) -> Frame {
        let (before, angle) = (&self.before, self.edit.angle());
        if self.is_proposal() {
            let ratio = self.sides(self.edit.ratio());
            return largest(before, angle, ratio.unwrap_or(self.full_image()));
        }
        fitted(&self.framing, before, angle, self.edit.placed().as_ref())
    }

    /// The frame that is seen in a picture with the frame `shown`, which has all that the edit receives
    /// ([`EditChain::opened`]). That picture can have been made for an angle that the edit had a moment ago. `None` if it is not one of
    /// this edit.
    pub fn frame_in(&self, shown: &Frame) -> Option<Frame> {
        self.frame_for(shown, |angle| self.edit.with_angle(angle))
    }

    /// The same where `turned` gives the edit at the angle that the picture was made for.
    fn frame_for(
        &self,
        shown: &Frame,
        turned: impl FnOnce(f32) -> Result<Compose, EditError>,
    ) -> Option<Frame> {
        let angle = shown.opened_angle()?;
        if opened(&self.before, angle) != *shown {
            return None;
        }
        let edit = turned(angle).ok()?;
        let frames = [self.with(edit).frame(), self.frame()];
        // If no frame fits, the edit does not turn the photo, whatever its angle is.
        let mut frames = frames.into_iter();
        frames.find(|frame| shown.part_of(frame).is_some())
    }

    /// Whether the photo lies in the image otherwise than before the edit.
    pub(crate) fn is_turned(&self) -> bool {
        self.frame().pose() != self.before.pose()
    }

    /// The corners of the area in which the frame must lie, one after the other, in an image in which the photo lies like
    /// this.
    pub fn area_in(&self, pose: &Pose) -> [[f64; 2]; 4] {
        let corners = self.before.part().corners();
        corners.map(|corner| pose.from_photo(self.before.pose().to_photo(corner)))
    }

    /// The edit with the proposal placed, or as it is if its frame is no proposal.
    pub fn accepted(&self) -> Compose {
        if self.is_proposal() {
            self.edit.with_placed(Some(Placed::like(&self.frame())))
        } else {
            self.edit
        }
    }

    /// The edit after dragging this part of its frame so far to the right and down, in pixels of the image. The frame goes as far as
    /// it can, and keeps its ratio unless that is free. If it then is where it was, the edit stays as it is.
    pub fn dragged(&self, grip: Grip, offset: [f64; 2]) -> Compose {
        let seen = self.frame();
        let placed = if grip == Grip::default() {
            let placed = Placed::like(&seen);
            let [x, y] = seen.pose().from_photo(placed.center());
            let center = seen.pose().to_photo([x + offset[0], y + offset[1]]);
            Some(Placed::at(center, placed.size()))
        } else {
            let part = self.resized(&seen, grip, offset);
            part.map(|part| Placed::like(&Frame::new(*seen.pose(), part)))
        };
        let Some(placed) = placed else {
            return self.edit;
        };
        let edit = self.edit.with_placed(Some(placed));
        let frame = self.with(edit).frame();
        if frame == seen {
            self.edit
        } else {
            edit.with_placed(Some(Placed::like(&frame)))
        }
    }

    /// The edit with another ratio. Its frame keeps its center and its area, as far as they fit.
    pub fn with_ratio(&self, ratio: Ratio) -> Compose {
        let sides = self.sides(ratio);
        let base = self.base();
        let is_same = ratio == self.edit.ratio();
        let [width, height] = base.size();
        let lies_as_it_should = sides.is_none_or(|sides| lies_like(sides, width, height));
        if is_same && (self.edit.placed().is_none() || lies_as_it_should) {
            return self.edit;
        }
        let size = sides.map_or(base.size(), |sides| {
            let stretch = f64::from(sides.width) / f64::from(sides.height);
            let area = width * height;
            [(area * stretch).sqrt(), (area / stretch).sqrt()]
        });
        let edit = self.edit.with_ratio(ratio);
        edit.with_placed(Some(Placed::at(base.center(), size)))
    }

    /// The edit with its frame standing if it lay, and lying if it stood, around the same center. A square stays as it is.
    pub fn swapped(&self) -> Compose {
        let base = self.base();
        let [width, height] = base.size();
        if width == height {
            return self.edit;
        }
        let edit = self.edit.with_ratio(swapped(self.edit.ratio()));
        edit.with_placed(Some(Placed::at(base.center(), [height, width])))
    }

    /// The edit with another angle in degrees. The frame that the user placed stays as it is.
    ///
    /// # Errors
    ///
    /// When the angle is out of range.
    pub fn with_angle(&self, angle: f32) -> Result<Compose, EditError> {
        if angle == self.edit.angle() {
            return Ok(self.edit);
        }
        self.accepted().with_angle(angle)
    }

    /// The edit with the photo and the frame on it turned by 90° more, clockwise or else counterclockwise.
    pub fn quarter_turned(&self, clockwise: bool) -> Compose {
        let angle = self.angle_after(if clockwise { 90.0 } else { -90.0 });
        let accepted = self.accepted();
        // Always in range.
        let edit = accepted.with_angle(angle).unwrap_or(accepted);
        let edit = edit.with_ratio(match edit.ratio() {
            Ratio::Of(_) => swapped(edit.ratio()),
            // These belong to the photo, and turn with it.
            other => other,
        });
        let turned = |placed: Placed| {
            let [width, height] = placed.size();
            Some(Placed::at(placed.center(), [height, width]))
        };
        if let Some(placed) = edit.placed() {
            return edit.with_placed(turned(placed));
        }
        // At exactly 45°, the frame as shot lies as it does upright, whichever way the photo is turned.
        let (width, height) = self.frame().size();
        let (new_width, new_height) = self.with(edit).frame().size();
        if width.cmp(&height) == new_height.cmp(&new_width) {
            edit
        } else {
            edit.with_placed(turned(self.base()))
        }
    }

    /// The edit's angle after turning the photo by this many degrees more, at most half a turn.
    fn angle_after(&self, degrees: f64) -> f32 {
        let angle = f64::from(self.edit.angle()) + degrees;
        let angle = if angle > 180.0 {
            angle - 360.0
        } else if angle < -180.0 {
            angle + 360.0
        } else {
            angle
        };
        ((angle * ANGLE_PARTS).round() / ANGLE_PARTS) as f32
    }

    /// What a ratio, a swap and a quarter turn start from: the frame that the user placed. Without one, it is the frame as shot, as
    /// large as it is without an angle, or the proposal.
    fn base(&self) -> Placed {
        if let Some(placed) = self.edit.placed() {
            return placed;
        }
        let seen = self.frame();
        if self.is_proposal() {
            return Placed::like(&seen);
        }
        let straight = Placed::like(&fitted(&self.framing, &self.before, 0.0, None));
        let [width, height] = straight.size();
        let (seen_width, seen_height) = seen.size();
        if (width > height) == (seen_width > seen_height) {
            straight
        } else {
            Placed::at(straight.center(), [height, width])
        }
    }

    /// The ratio of all that the edit receives, as it is seen after the turn.
    fn full_image(&self) -> AspectRatio {
        // No photo has sides that are too long for it.
        let side = |side: usize| u32::try_from(side).unwrap_or(u32::MAX);
        let (width, height) = self.before.size();
        let ratio = AspectRatio {
            width: side(width),
            height: side(height),
        };
        let angle = Angle::of(self.edit.angle());
        if angle.sin.abs() > angle.cos.abs() {
            ratio.swapped()
        } else {
            ratio
        }
    }

    /// The two sides of this ratio, as they are seen at the edit's angle. `None` if it is free.
    fn sides(&self, ratio: Ratio) -> Option<AspectRatio> {
        match ratio {
            Ratio::AsShot => {
                let as_shot = self.framing.ratio_as_shot();
                let (pose, _) = turned(&self.before, Angle::of(self.edit.angle()));
                let is_across = pose.is_across();
                Some(if is_across {
                    as_shot.swapped()
                } else {
                    as_shot
                })
            }
            Ratio::Free => None,
            Ratio::FullImage => Some(self.full_image()),
            Ratio::Of(ratio) => Some(ratio.sides()),
        }
    }

    /// Where the frame `seen` is after dragging this edge or corner of it. `None` if no size fits.
    fn resized(&self, seen: &Frame, grip: Grip, [right, down]: [f64; 2]) -> Option<Part> {
        let angle = if seen.pose() == self.before.pose() {
            0.0
        } else {
            self.edit.angle()
        };
        let (_, turning) = turned(&self.before, Angle::of(angle));
        let area = Area::new(&turning, self.before.part());
        let part = seen.part();
        let (width, height) = (part.width as f64, part.height as f64);
        let lines = [
            Line::new(grip.across, part.left as f64, width),
            Line::new(grip.down, part.top as f64, height),
        ];
        // Beyond the image, the pointer asks for no more than at its edge. Otherwise a corner could end up as a thin strip.
        let (image_width, image_height) = seen.pose().size();
        let wanted = [
            lines[0].wanted(right, image_width as f64),
            lines[1].wanted(down, image_height as f64),
        ];
        // A frame that the user turned by typing an angle lies as it did before, and its ratio with it.
        let sides = self.sides(self.edit.ratio()).map(|sides| {
            if lies_like(sides, width, height) {
                sides
            } else {
                sides.swapped()
            }
        });
        let limits = self.limits(&lines, angle);
        let found = match sides {
            Some(sides) => {
                let sides = [f64::from(sides.width), f64::from(sides.height)];
                let longer = sides[0].max(sides[1]);
                let sides = sides.map(|side| side / longer);
                // The closest size of this ratio to what the pointer asks for. An edge asks for its own direction only.
                let asks = [grip.across, grip.down].map(|end| f64::from(u8::from(end.is_some())));
                let sum = |weight: fn(f64, f64) -> f64| {
                    let terms = (0..2).map(|at| asks[at] * weight(sides[at], wanted[at]));
                    terms.sum::<f64>()
                };
                let longer = sum(|side, wanted| side * wanted) / sum(|side, _| side * side);
                let most = limits.iter().filter_map(|limit| limit.most_along(sides));
                let longer = most.fold(longer, f64::min).round().max(1.0) as u64;
                let sizes = (1..=longer).rev().take(TRIES as usize);
                sizes
                    .map(|longer| sides.map(|side| (side * longer as f64).round().max(1.0)))
                    .find_map(|size| fitting(&area, &lines, size))?
            }
            None => {
                let [wide, high] = match (grip.across, grip.down) {
                    (Some(_), Some(_)) => closest(&limits, wanted),
                    (Some(_), None) => [along(&limits, 0, wanted[0], height), height],
                    (None, _) => [width, along(&limits, 1, wanted[1], width)],
                };
                let down = |size: f64| (size + 1e-9).floor().max(1.0);
                let near = |size: f64| size.round().max(1.0);
                let sizes = [
                    [near(wide), near(high)],
                    [near(wide), down(high)],
                    [down(wide), near(high)],
                    [down(wide), down(high)],
                ];
                let mut sizes = sizes.into_iter();
                sizes.find_map(|size| fitting(&area, &lines, size))?
            }
        };
        Some(found)
    }

    /// What keeps a frame inside the area while it is resized along these lines, at this angle.
    fn limits(&self, lines: &[Line; 2], angle: f32) -> Vec<Limit> {
        let (_, turning) = turned(&self.before, Angle::of(angle));
        let part = self.before.part();
        let edges = [
            (part.left as f64, part.right() as f64),
            (part.top as f64, part.bottom() as f64),
        ];
        let origin = turning.place_before([0.0; 2]);
        let way = |to: [f64; 2]| {
            let [x, y] = turning.place_before(to);
            [x - origin[0], y - origin[1]]
        };
        let (across, down) = (way([1.0, 0.0]), way([0.0, 1.0]));
        let mut limits = Vec::new();
        for (x, grows_x) in lines[0].ends() {
            for (y, grows_y) in lines[1].ends() {
                let at = turning.place_before([x, y]);
                for (axis, (start, end)) in edges.into_iter().enumerate() {
                    let share = [grows_x * across[axis], grows_y * down[axis]];
                    limits.push(Limit {
                        share,
                        room: end - at[axis],
                    });
                    limits.push(Limit {
                        share: share.map(|share| -share),
                        room: at[axis] - start,
                    });
                }
            }
        }
        limits
    }
}

/// The ratio with its sides swapped. Only one of two numbers has such.
fn swapped(ratio: Ratio) -> Ratio {
    match ratio {
        Ratio::Of(ratio) => Ratio::Of(ratio.swapped()),
        other => other,
    }
}

/// Whether a ratio lies if this width and height do, and stands if they do. A square goes with both.
fn lies_like(sides: AspectRatio, width: f64, height: f64) -> bool {
    let (one, other) = (f64::from(sides.width), f64::from(sides.height));
    (one - other) * (width - height) >= 0.0
}

/// One direction of a frame that is being resized.
#[derive(Debug, Clone, Copy)]
struct Line {
    /// Which end is dragged.
    end: Option<End>,
    start: f64,
    length: f64,
}

impl Line {
    fn new(end: Option<End>, start: f64, length: f64) -> Self {
        Self { end, start, length }
    }

    /// The length that the pointer asks for after moving this far, in an image that is this long.
    fn wanted(&self, moved: f64, image: f64) -> f64 {
        let length = match self.end {
            Some(End::Start) => (self.length - moved).min(self.start + self.length),
            Some(End::End) => (self.length + moved).min(image - self.start),
            None => self.length,
        };
        length.max(1.0)
    }

    /// Where both ends are at a length of 0, and how far each moves for each pixel of length. If neither is dragged, the middle
    /// stays.
    fn ends(&self) -> [(f64, f64); 2] {
        let last = self.start + self.length;
        match self.end {
            Some(End::Start) => [(last, -1.0), (last, 0.0)],
            Some(End::End) => [(self.start, 0.0), (self.start, 1.0)],
            None => {
                let middle = self.start + self.length / 2.0;
                [(middle, -0.5), (middle, 0.5)]
            }
        }
    }

    /// The first pixel at this length, and the next best one if the middle stays between two.
    fn starts(&self, length: f64) -> [f64; 2] {
        let (at, grows) = self.ends()[0];
        let start = at + grows * length;
        [start.floor(), start.ceil()]
    }
}

/// The frame with this whole width and height along these lines, if it lies in the area.
fn fitting(area: &Area<'_>, lines: &[Line; 2], [width, height]: [f64; 2]) -> Option<Part> {
    let [lefts, tops] = [lines[0].starts(width), lines[1].starts(height)];
    let mut corners = lefts
        .into_iter()
        .flat_map(|left| tops.map(|top| [left, top]));
    let fits = |corner: &[f64; 2]| {
        corner.iter().all(|at| *at >= 0.0) && area.holds(*corner, (width, height))
    };
    let [left, top] = corners.find(fits)?;
    Some(Part {
        left: left as usize,
        top: top as usize,
        width: width as usize,
        height: height as usize,
    })
}

/// A straight edge that a corner of the frame must not cross: the width and the height, each times its share, must add up to no more
/// than the room.
#[derive(Debug, Clone, Copy)]
struct Limit {
    share: [f64; 2],
    room: f64,
}

/// A share below this is only what rounding left of 0.
const NOTHING: f64 = 1e-12;

impl Limit {
    fn sum(&self, [width, height]: [f64; 2]) -> f64 {
        self.share[0] * width + self.share[1] * height
    }

    /// How many times this width and height a frame can have. `None` if it can grow without end.
    fn most_along(&self, size: [f64; 2]) -> Option<f64> {
        let sum = self.sum(size);
        (sum > NOTHING).then_some(self.room / sum)
    }
}

/// The width, or the height with an `axis` of 1, that is closest to the one wanted if the other stays like this.
fn along(limits: &[Limit], axis: usize, wanted: f64, other: f64) -> f64 {
    let limits = limits.iter().filter(|limit| limit.share[axis] > NOTHING);
    let most = limits.map(|limit| (limit.room - limit.share[1 - axis] * other) / limit.share[axis]);
    most.fold(wanted, f64::min)
}

/// The width and height within all limits that are closest to these, so that a corner slides along an edge of the area.
fn closest(limits: &[Limit], wanted: [f64; 2]) -> [f64; 2] {
    let at_least = [[-1.0, 0.0], [0.0, -1.0]].map(|share| Limit { share, room: -1.0 });
    let mut all: Vec<Limit> = limits.to_vec();
    all.retain(|limit| limit.share.iter().any(|share| share.abs() > NOTHING));
    all.extend(at_least);
    let onto = |limit: &Limit| {
        let [across, down] = limit.share;
        let beyond = (limit.sum(wanted) - limit.room) / (across * across + down * down);
        [wanted[0] - beyond * across, wanted[1] - beyond * down]
    };
    let crossing = |one: &Limit, other: &Limit| {
        let ([a, b], [c, d]) = (one.share, other.share);
        let area = a * d - b * c;
        let crossing = || {
            [
                (one.room * d - b * other.room) / area,
                (a * other.room - one.room * c) / area,
            ]
        };
        (area.abs() > NOTHING).then(crossing)
    };
    let crossings = all.iter().enumerate().flat_map(|(number, one)| {
        let others = all[number + 1..].iter();
        others.filter_map(move |other| crossing(one, other))
    });
    let places = [wanted].into_iter();
    let places = places.chain(all.iter().map(onto)).chain(crossings);
    let is_within = |size: &[f64; 2]| {
        all.iter()
            .all(|limit| limit.sum(*size) <= limit.room + 1e-6)
    };
    let distance = |size: &[f64; 2]| (size[0] - wanted[0]).hypot(size[1] - wanted[1]);
    let within = places.filter(is_within);
    within
        .min_by(|one, other| distance(one).total_cmp(&distance(other)))
        .unwrap_or([1.0; 2])
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::compose::{ChosenRatio, Guide};
    use crate::edit::Edit;

    pub(super) type Tested = Result<(), Box<dyn Error>>;

    pub(super) const PHOTO: (usize, usize) = (6000, 4000);

    pub(super) fn framing(photo: (usize, usize)) -> Framing {
        let ratio = AspectRatio {
            width: 3,
            height: 2,
        };
        Framing::new(photo, ratio)
    }

    /// A single edit in a photo with this size.
    pub(super) fn alone(edit: Compose, photo: (usize, usize)) -> Result<Placing, Box<dyn Error>> {
        let edits = vec![Edit::new(EditKind::Compose(edit))];
        let placing = Placing::new(&EditChain { edits }, 0, &framing(photo));
        Ok(placing.ok_or("no compose edit")?)
    }

    fn ratio(text: &str) -> Result<Ratio, Box<dyn Error>> {
        Ok(Ratio::Of(ChosenRatio::parse(text).ok_or("no ratio")?))
    }

    pub(super) fn placed(center: [f64; 2], size: [f64; 2]) -> Result<Compose, Box<dyn Error>> {
        Ok(Compose::default().with_placed(Some(Placed::new(center, size)?)))
    }

    /// Numbers that look random, and are the same each time.
    pub(super) struct Dice(pub(super) u64);

    impl Dice {
        fn below(&mut self, end: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
            self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % end
        }

        /// One between these.
        pub(super) fn between(&mut self, low: f64, high: f64) -> f64 {
            low + (high - low) * self.below(1_000_001) as f64 / 1e6
        }
    }

    const GRIPS: [Grip; 9] = {
        const ENDS: [Option<End>; 3] = [None, Some(End::Start), Some(End::End)];
        let mut grips = [Grip {
            across: None,
            down: None,
        }; 9];
        let mut at = 0;
        while at < 9 {
            grips[at] = Grip {
                across: ENDS[at % 3],
                down: ENDS[at / 3],
            };
            at += 1;
        }
        grips
    };

    /// Whether all corners of the frame are in the area, which is not upright in general.
    pub(super) fn is_inside(placing: &Placing) -> bool {
        let frame = placing.frame();
        let area = placing.before.part();
        let across = area.left as f64 - 1e-6..=area.right() as f64 + 1e-6;
        let down = area.top as f64 - 1e-6..=area.bottom() as f64 + 1e-6;
        let mut corners = frame.part().corners().into_iter().map(|corner| {
            let photo = frame.pose().to_photo(corner);
            placing.before.pose().from_photo(photo)
        });
        corners.all(|[x, y]| across.contains(&x) && down.contains(&y))
    }

    #[test]
    fn test_no_series_of_actions_makes_a_frame_that_is_not_allowed() -> Tested {
        let mut dice = Dice(127);
        let ratios = ["1:1", "5:4", "4:3", "2:3", "16:9", "1:100", "10000:101"];
        let mut choices = vec![Ratio::AsShot, Ratio::Free, Ratio::FullImage];
        for text in ratios {
            choices.push(ratio(text)?);
        }
        for series in 0..60 {
            let photo = [PHOTO, (4000, 6000), (301, 200), (40, 3), (1, 1)][series % 5];
            let framing = framing(photo);
            let first = Compose::new(1, choices[dice.below(10) as usize], Guide::None)?;
            let mut chain = EditChain {
                edits: vec![Edit::new(EditKind::Compose(first)); 1 + series % 3],
            };
            for _ in 0..120 {
                let at = dice.below(chain.edits.len() as u64) as usize;
                let placing = Placing::new(&chain, at, &framing).ok_or("no compose edit")?;
                let edit = match dice.below(10) {
                    0..3 => {
                        let far = photo.0.max(photo.1) as f64 * [0.1, 1.5][dice.below(2) as usize];
                        let offset = [dice.between(-far, far), dice.between(-far, far)];
                        placing.dragged(GRIPS[dice.below(9) as usize], offset)
                    }
                    3 => placing.with_ratio(choices[dice.below(10) as usize]),
                    4 => placing.swapped(),
                    5 => placing
                        .with_angle((dice.between(-180.0, 180.0) * 10.0) as i32 as f32 / 10.0)?,
                    6 => placing.quarter_turned(dice.below(2) == 0),
                    7 | 8 => {
                        let far = photo.0.max(photo.1) as f64;
                        let mut place = || [dice.between(-far, far), dice.between(-far, far)];
                        let (pivot, from, to) = (placing.nearest(place()), place(), place());
                        placing.turned_by(pivot, from, to).unwrap_or(placing.edit)
                    }
                    _ => placing.accepted(),
                };
                // What a project would be refused for.
                Compose::new(edit.version(), edit.ratio(), edit.guide())?
                    .with_angle(edit.angle())?;
                if let Some(placed) = edit.placed() {
                    Placed::new(placed.center(), placed.size())?;
                }
                chain.edits[at] = Edit::new(EditKind::Compose(edit));
                let mut last = Frame::whole(photo);
                for at in 0..chain.edits.len() {
                    let placing = Placing::new(&chain, at, &framing).ok_or("no compose edit")?;
                    let (width, height) = placing.frame().size();
                    assert!(width > 0 && height > 0);
                    assert!(is_inside(&placing), "{placing:?}");
                    assert_eq!(placing.before, last);
                    last = placing.edit().frame(&framing, &last);
                }
                assert_eq!(chain.frame(&framing), last);
            }
        }
        Ok(())
    }

    #[test]
    fn test_dragged_moves_the_frame_by_whole_pixels_up_to_the_edge() -> Tested {
        let placing = alone(placed([3000.0, 2000.0], [600.0, 400.0])?, PHOTO)?;
        let moved = |offset| {
            placing
                .with(placing.dragged(Grip::default(), offset))
                .frame()
        };
        for (offset, corner) in [
            ([10.0, -20.0], (2710, 1780)),
            ([0.4, 0.0], (2700, 1800)),
            ([-1e6, 30.0], (0, 1830)),
            ([1e6, 1e6], (5400, 3600)),
        ] {
            let part = moved(offset).part();
            assert_eq!((part.left, part.top), corner, "{offset:?}");
            assert_eq!(part.size(), (600, 400));
        }
        // Not a pixel further, so nothing is changed.
        assert_eq!(
            placing.dragged(Grip::default(), [0.3, 0.3]),
            *placing.edit()
        );
        Ok(())
    }

    #[test]
    fn test_dragged_keeps_the_ratio_unless_it_is_free() -> Tested {
        let edit = placed([3000.0, 2000.0], [600.0, 400.0])?;
        let drag = |edit: Compose, across, down, offset| -> Result<Part, Box<dyn Error>> {
            let placing = alone(edit, PHOTO)?;
            let edit = placing.dragged(Grip { across, down }, offset);
            Ok(placing.with(edit).frame().part())
        };
        let part = |left, top, width, height| Part {
            left,
            top,
            width,
            height,
        };
        let (start, end) = (Some(End::Start), Some(End::End));
        for (across, down, offset, expected) in [
            // An edge keeps the middle of the other direction, and a corner the one opposite.
            (end, None, [300.0, 50.0], part(2700, 1700, 900, 600)),
            (start, None, [300.0, 0.0], part(3000, 1900, 300, 200)),
            (None, start, [0.0, -200.0], part(2550, 1600, 900, 600)),
            (end, end, [300.0, 200.0], part(2700, 1800, 900, 600)),
            (start, start, [-300.0, -200.0], part(2400, 1600, 900, 600)),
            // As far as the photo goes.
            (end, end, [1e5, 1e5], part(2700, 1800, 3300, 2200)),
            // Never through itself.
            (end, end, [-1e5, -1e5], part(2700, 1800, 1, 1)),
        ] {
            assert_eq!(drag(edit, across, down, offset)?, expected, "{offset:?}");
        }
        let free = edit.with_ratio(Ratio::Free);
        for (across, down, offset, expected) in [
            (end, None, [300.0, 50.0], part(2700, 1800, 900, 400)),
            (None, end, [0.0, 1e5], part(2700, 1800, 600, 2200)),
            (start, end, [-100.0, 50.0], part(2600, 1800, 700, 450)),
            (start, end, [1e5, 50.0], part(3299, 1800, 1, 450)),
            (end, start, [1e5, -50.0], part(2700, 1750, 3300, 450)),
        ] {
            assert_eq!(drag(free, across, down, offset)?, expected, "{offset:?}");
        }
        Ok(())
    }

    #[test]
    fn test_dragged_keeps_the_opposite_side_in_a_turned_photo() -> Tested {
        for angle in [7.3, -33.0, 90.0, 141.0] {
            for ratio in [Ratio::AsShot, Ratio::Free] {
                let edit = placed([3000.0, 2000.0], [900.0, 600.0])?.with_ratio(ratio);
                let placing = alone(edit.with_angle(angle)?, PHOTO)?;
                let before = placing.frame().part();
                for grip in GRIPS {
                    let outward = [grip.across, grip.down].map(|end| match end {
                        Some(End::Start) => -1e5,
                        Some(End::End) => 1e5,
                        None => 0.0,
                    });
                    let found = placing.with(placing.dragged(grip, outward));
                    let after = found.frame().part();
                    assert!(is_inside(&found));
                    let words = format!("{angle}, {ratio}, {grip:?}: {before:?}, {after:?}");
                    match grip.across {
                        Some(End::Start) => assert_eq!(after.right(), before.right(), "{words}"),
                        Some(End::End) => assert_eq!(after.left, before.left, "{words}"),
                        None => {}
                    }
                    match grip.down {
                        Some(End::Start) => assert_eq!(after.bottom(), before.bottom(), "{words}"),
                        Some(End::End) => assert_eq!(after.top, before.top, "{words}"),
                        None => {}
                    }
                    if grip != Grip::default() {
                        // A free corner goes as close to the pointer as it can, which can make one side shorter.
                        let is_corner = grip.across.is_some() && grip.down.is_some();
                        if ratio == Ratio::AsShot || !is_corner {
                            let (width, height) = before.size();
                            assert!(after.width >= width && after.height >= height, "{words}");
                        }
                        // It does go to the edge.
                        assert!(after.size().0 * after.size().1 > 2 * 900 * 600, "{words}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_with_ratio_keeps_the_center_and_the_area() -> Tested {
        let edit = placed([2000.0, 1500.0], [1200.0, 800.0])?;
        let start = alone(edit, PHOTO)?;
        for (text, size) in [
            ("1:1", (980, 980)),
            ("16:9", (1306, 735)),
            ("2:3", (800, 1200)),
        ] {
            let found = start.with(start.with_ratio(ratio(text)?)).frame();
            assert_eq!(found.size(), size, "{text}");
            let [x, y] = Placed::like(&found).center();
            assert!((x - 2000.0).abs() <= 0.5 && (y - 1500.0).abs() <= 0.5);
        }
        Ok(())
    }

    #[test]
    fn test_with_ratio_back_and_forth_does_not_shrink_the_frame() -> Tested {
        for angle in [0.0, 12.5, 90.0] {
            // None of the other ratios fits with the same area here.
            let edit = placed([3000.0, 2000.0], [5400.0, 3600.0])?.with_angle(angle)?;
            let start = alone(edit, PHOTO)?;
            let mut placing = start;
            for _ in 0..50 {
                for text in ["1:1", "16:9", "1:10", "4:5", "3:2"] {
                    placing = placing.with(placing.with_ratio(ratio(text)?));
                    assert!(is_inside(&placing));
                }
                let free = placing.with(placing.with_ratio(Ratio::Free));
                assert_eq!(free.frame(), placing.frame());
            }
            assert_eq!(placing.frame(), start.frame(), "{angle}");
            // Nor does swapping the sides.
            let mut swapped = start;
            for _ in 0..50 {
                swapped = swapped.with(swapped.swapped());
            }
            assert_eq!(swapped.edit(), start.edit());
        }
        Ok(())
    }

    #[test]
    fn test_with_angle_and_back_gives_the_frame_that_was_placed() -> Tested {
        for edit in [
            Compose::default(),
            placed([5000.0, 3000.0], [1800.0, 1200.0])?,
        ] {
            let start = alone(edit, PHOTO)?;
            let mut placing = start;
            for angle in [45.0, -3.2, 179.9, 0.1, 0.0] {
                placing = placing.with(placing.with_angle(angle)?);
                assert!(is_inside(&placing));
            }
            assert_eq!(placing.edit(), start.edit());
            assert!(placing.with_angle(180.1).is_err());
        }
        Ok(())
    }

    #[test]
    fn test_quarter_turned_turns_the_frame_with_the_photo() -> Tested {
        let edits = [
            Compose::default(),
            Compose::default().with_angle(45.0)?,
            Compose::default().with_angle(-5.3)?,
            placed([1000.0, 700.0], [900.0, 1200.0])?.with_angle(5.3)?,
            placed([5900.0, 700.0], [1600.0, 900.0])?.with_ratio(ratio("16:9")?),
            Compose::new(1, ratio("16:9")?, Guide::None)?,
        ];
        for edit in edits {
            for clockwise in [true, false] {
                let start = alone(edit, PHOTO)?;
                let mut placing = start.with(start.accepted());
                let (width, height) = start.frame().size();
                for turn in 1..=4 {
                    placing = placing.with(placing.quarter_turned(clockwise));
                    let (new_width, new_height) = placing.frame().size();
                    let (wide, high) = if turn % 2 == 0 {
                        (width, height)
                    } else {
                        (height, width)
                    };
                    let is_close = new_width.abs_diff(wide) <= 2 && new_height.abs_diff(high) <= 2;
                    assert!(is_close, "{edit:?}, {turn}: {:?}", placing.frame());
                    let [x, y] = Placed::like(&start.frame()).center();
                    let [u, v] = Placed::like(&placing.frame()).center();
                    assert!((x - u).hypot(y - v) < 3.0, "{edit:?}, {turn}");
                }
                assert_eq!(placing.edit().angle(), edit.angle());
                assert_eq!(placing.edit().ratio(), edit.ratio());
            }
        }
        Ok(())
    }

    #[test]
    fn test_a_waiting_edit_proposes_the_largest_frame_in_the_middle() -> Tested {
        for (photo, text, expected) in [
            (PHOTO, "1:1", (1000, 0, 4000, 4000)),
            (PHOTO, "2:3", (1666, 0, 2667, 4000)),
            ((4000, 6000), "4:5", (0, 500, 4000, 5000)),
        ] {
            let edit = Compose::new(1, ratio(text)?, Guide::None)?;
            let placing = alone(edit, photo)?;
            assert!(placing.is_proposal());
            let part = placing.frame().part();
            let found = (part.left, part.top, part.width, part.height);
            assert_eq!(found, expected, "{text}");
            let accepted = placing.with(placing.accepted());
            assert!(!accepted.is_proposal());
            assert_eq!(accepted.frame(), placing.frame());
            assert_eq!(accepted.accepted(), *accepted.edit());
            // Choosing the same ratio again changes nothing. Anything else places it.
            assert_eq!(placing.with_ratio(edit.ratio()), edit);
            for changed in [
                placing.with_ratio(Ratio::Free),
                placing.with_angle(3.0)?,
                placing.quarter_turned(true),
                placing.dragged(Grip::default(), [-50.0, -50.0]),
            ] {
                assert!(changed.placed().is_some());
            }
        }
        Ok(())
    }

    #[test]
    fn test_frame_in_finds_the_frame_of_an_earlier_angle() -> Tested {
        let first = placed([2500.0, 1800.0], [3000.0, 2000.0])?.with_angle(20.0)?;
        let second = Compose::default().with_angle(4.0)?;
        let edits = [first, second].map(|edit| Edit::new(EditKind::Compose(edit)));
        let chain = EditChain {
            edits: edits.to_vec(),
        };
        let framing = framing(PHOTO);
        let placing = Placing::new(&chain, 1, &framing).ok_or("no compose edit")?;
        let shown = |chain: &EditChain, at| -> Result<Frame, Box<dyn Error>> {
            let opened = chain.opened(at, &framing).ok_or("no compose edit")?;
            Ok(opened.frame(&framing))
        };
        let now = shown(&chain, 1)?;
        assert!(now.is_open());
        assert_eq!(placing.frame_in(&now), Some(placing.frame()));
        let later = placing.with(placing.with_angle(-8.0)?);
        assert_eq!(later.frame_in(&now), Some(placing.frame()));
        // That of another edit, or one that is not open.
        assert_eq!(placing.frame_in(&shown(&chain, 0)?), None);
        assert_eq!(placing.frame_in(&placing.frame()), None);
        Ok(())
    }
}
