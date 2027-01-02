//! The strip under the photo: where its steps are, and what the pointer does to them. Nothing here draws, so that all
//! of it can be tested without a window.
//!
//! Places along the strip are in logical pixels from the left end of everything in it, scrolled out of view or not.

use std::sync::Arc;

use editor_core::edit::EditChain;
use editor_core::state::Step;

use crate::picture::Picture;

/// How wide a step is.
pub const STEP_WIDTH: f32 = 136.0;

/// The space before, between and after the steps.
pub const GAP: f32 = 8.0;

/// How much room there is for adding an edit, after the last step.
pub const ADD_WIDTH: f32 = 130.0;

/// How much room the button beside the strip takes, while there is one.
pub const NEXT_WIDTH: f32 = 128.0;

/// From the start of a step to that of the next.
const PITCH: f32 = STEP_WIDTH + GAP;

/// How far the pointer must move before it drags an edit, so that an unsteady click does not.
const DRAG_START: f32 = 5.0;

/// How close to an end of the visible part the pointer scrolls the strip while it drags an edit.
const PULL_ZONE: f32 = 48.0;

/// How fast it does so at the very end, in logical pixels per second.
const PULL_SPEED: f32 = 1200.0;

/// A part of a picture: its left and top edge, and its width and height, as shares of those of the picture.
pub type Share = [f32; 4];

/// All of a picture.
pub const WHOLE: Share = [0.0, 0.0, 1.0, 1.0];

/// What the strip shows.
#[derive(Debug)]
pub struct Strip {
    /// The sensor stage, and then every edit in order.
    pub steps: Vec<StripStep>,
    /// The step whose controls are shown.
    pub selected: Step,
    /// Whether edits can be added, moved and removed.
    pub may_change: bool,
    /// Whether the chain has room for another edit.
    pub has_room: bool,
    /// The edit that is being dragged, and before which edit it would land. One past the last is the end.
    pub dragged: Option<(usize, usize)>,
    /// Whether the strip scrolls because an edit is dragged to one of its ends.
    pub is_pulled: bool,
}

/// One step in the strip.
#[derive(Debug)]
pub struct StripStep {
    /// What it is called.
    pub name: &'static str,
    /// The image after it, once there is one. It can be of an earlier chain until the next exact preview.
    pub picture: Option<Arc<Picture>>,
    /// Which part of the picture is to be seen.
    pub part: Share,
    /// Whether it is an edit that is not applied.
    pub is_skipped: bool,
    /// Whether it is an edit that waits for the user. Never one that is skipped.
    pub needs_input: bool,
}

/// The next edit of this chain after the step `selected` that waits for the user. After the last comes the first, so it can be
/// the selected one itself. `None` if none waits.
pub fn next_waiting(chain: &EditChain, selected: Step) -> Option<Step> {
    let is_later = |at: &usize| match selected {
        Step::SensorStage => true,
        Step::Edit(edit) => *at > edit,
    };
    let places = || chain.waiting().map(|(at, _)| at);
    let next = places().find(is_later).or_else(|| places().next());
    next.map(Step::Edit)
}

/// Where a step starts.
fn start(step: Step) -> f32 {
    let before = match step {
        Step::SensorStage => 0,
        Step::Edit(at) => at + 1,
    };
    GAP + before as f32 * PITCH
}

/// How long everything in the strip is, for a chain of this many edits.
fn length(edits: usize) -> f32 {
    start(Step::Edit(edits)) + ADD_WIDTH + GAP
}

/// The step at this place, in a chain of this many edits. `None` between steps and past the last.
pub fn step_at(at: f32, edits: usize) -> Option<Step> {
    let from_first = at - GAP;
    if from_first < 0.0 || from_first % PITCH >= STEP_WIDTH {
        return None;
    }
    match (from_first / PITCH) as usize {
        0 => Some(Step::SensorStage),
        edit if edit <= edits => Some(Step::Edit(edit - 1)),
        _ => None,
    }
}

/// An edit that the pointer holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    /// Its place in the chain.
    edit: usize,
    /// Where the pointer took hold of it.
    start: f32,
    /// Where the pointer is now.
    at: f32,
    /// Whether the pointer has moved far enough for a drag.
    has_moved: bool,
}

impl Drag {
    /// The pointer takes hold of this edit at this place.
    pub fn new(edit: usize, at: f32) -> Self {
        Self {
            edit,
            start: at,
            at,
            has_moved: false,
        }
    }

    /// The pointer is at this place now.
    pub fn hold(&mut self, at: f32) {
        self.at = at;
        self.has_moved |= (at - self.start).abs() >= DRAG_START;
    }

    /// Whether the edit is dragged, and not just held.
    pub fn has_moved(&self) -> bool {
        self.has_moved
    }

    /// The edit that is dragged, and the one of this many before which it would land, or their number for the end.
    /// An edit lands before the first step whose middle is to the right of the pointer, but never before the sensor
    /// stage.
    pub fn landing(&self, edits: usize) -> Option<(usize, usize)> {
        let middle = |edit| start(Step::Edit(edit)) + STEP_WIDTH / 2.0;
        let before = (0..edits).position(|edit| middle(edit) > self.at);
        self.has_moved
            .then_some((self.edit, before.unwrap_or(edits)))
    }

    /// The edit that is dragged, and its place in the chain once it is let go here. `None` if that changes nothing.
    pub fn target(&self, edits: usize) -> Option<(usize, usize)> {
        let (from, before) = self.landing(edits)?;
        // Taking it out moves those after it one to the left.
        let to = if before > from { before - 1 } else { before };
        (to != from).then_some((from, to))
    }
}

/// Which part of the strip is visible.
#[derive(Debug, Default)]
pub struct Scroll {
    /// Where the visible part starts.
    offset: f32,
    /// How wide it is.
    room: f32,
    /// Where it is to start, if the strip is to be scrolled.
    wanted: Option<f32>,
}

impl Scroll {
    /// The visible part has this width now.
    pub fn resize(&mut self, room: f32) {
        self.room = room;
    }

    /// The user scrolled the strip to this place.
    pub fn moved_to(&mut self, offset: f32) {
        self.offset = offset;
    }

    /// The furthest that the strip scrolls, for a chain of this many edits.
    fn most(&self, edits: usize) -> f32 {
        (length(edits) - self.room).max(0.0)
    }

    /// Where the visible part starts. Like iced, this stops at the end of a strip that has become shorter.
    fn offset(&self, edits: usize) -> f32 {
        self.offset.min(self.most(edits))
    }

    /// The place along the strip that is this far from the left end of the visible part, for a chain of this many edits.
    pub fn place(&self, visible: f32, edits: usize) -> f32 {
        self.offset(edits) + visible
    }

    /// Scrolls no further than needed to make the whole of this step visible, in a chain of this many edits. For the
    /// last one, what comes after it too.
    pub fn show(&mut self, step: Step, edits: usize) {
        let start = start(step);
        let end = if step == Step::Edit(edits.saturating_sub(1)) {
            length(edits)
        } else {
            start + PITCH
        };
        // If there is not enough room for all of it, the start counts.
        let offset = self.offset(edits).max(end - self.room).min(start - GAP);
        self.scroll_to(offset, edits);
    }

    /// Scrolls for `seconds` while an edit is dragged to this far from the left end of the visible part. Gives whether
    /// the strip would scroll on.
    pub fn pull(&mut self, visible: f32, seconds: f32, edits: usize) -> bool {
        let before = (PULL_ZONE - visible).clamp(0.0, PULL_ZONE);
        let after = (visible - (self.room - PULL_ZONE)).clamp(0.0, PULL_ZONE);
        let speed = (after - before) / PULL_ZONE * PULL_SPEED;
        self.scroll_to(self.offset(edits) + speed * seconds, edits);
        (speed > 0.0 && self.offset < self.most(edits)) || (speed < 0.0 && self.offset > 0.0)
    }

    /// Scrolls to this place, as far as the strip goes.
    fn scroll_to(&mut self, offset: f32, edits: usize) {
        let offset = offset.clamp(0.0, self.most(edits));
        if offset != self.offset {
            self.offset = offset;
            self.wanted = Some(offset);
        }
    }

    /// Where to scroll the strip to now, if anywhere.
    pub fn take_wanted(&mut self) -> Option<f32> {
        self.wanted.take()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::compose::{Compose, Guide, Ratio};
    use editor_core::edit::{Edit, EditKind};

    use super::*;

    #[test]
    fn test_next_waiting_goes_around_from_the_selected_step() -> Result<(), Box<dyn Error>> {
        let edit = |ratio| Compose::new(1, ratio, Guide::None).map(EditKind::Compose);
        let chain = |waiting: &str| -> Result<EditChain, Box<dyn Error>> {
            let edits = waiting.chars().map(|sign| {
                let ratio = if sign == '.' {
                    Ratio::AsShot
                } else {
                    Ratio::Free
                };
                let enabled = sign != 's';
                Ok(Edit {
                    kind: edit(ratio)?,
                    enabled,
                })
            });
            let edits: Result<_, Box<dyn Error>> = edits.collect();
            Ok(EditChain { edits: edits? })
        };
        // A dot for an edit that does not wait, `w` for one that does, and `s` for one that would if it were not skipped.
        for (edits, selected, expected) in [
            ("", None, None),
            (".s.", Some(0), None),
            ("w.w", None, Some(0)),
            ("w.w", Some(0), Some(2)),
            ("w.w", Some(1), Some(2)),
            ("w.w", Some(2), Some(0)),
            ("sw.", Some(1), Some(1)),
            ("sw.", Some(2), Some(1)),
            (".ws", Some(1), Some(1)),
        ] {
            let selected = selected.map_or(Step::SensorStage, Step::Edit);
            let found = next_waiting(&chain(edits)?, selected);
            assert_eq!(found, expected.map(Step::Edit), "{edits} {selected:?}");
        }
        Ok(())
    }

    /// The middle of this edit.
    fn middle(edit: usize) -> f32 {
        start(Step::Edit(edit)) + STEP_WIDTH / 2.0
    }

    /// An edit of four, taken in its middle and dragged to this place.
    fn dragged(edit: usize, to: f32) -> Drag {
        let mut drag = Drag::new(edit, middle(edit));
        drag.hold(to);
        drag
    }

    #[test]
    fn test_step_at_finds_steps_and_not_what_lies_between() {
        for (at, expected) in [
            (-5.0, None),
            (7.9, None),
            (8.0, Some(Step::SensorStage)),
            (143.9, Some(Step::SensorStage)),
            (144.0, None),
            (152.0, Some(Step::Edit(0))),
            (middle(1), Some(Step::Edit(1))),
            (middle(2), None),
        ] {
            assert_eq!(step_at(at, 2), expected, "{at}");
        }
        assert_eq!(step_at(20.0, 0), Some(Step::SensorStage));
        assert_eq!(step_at(middle(0), 0), None);
        assert_eq!(step_at(middle(999), 1000), Some(Step::Edit(999)));
    }

    #[test]
    fn test_target_is_the_place_that_the_pointer_shows() {
        for (edit, to, expected) in [
            // To the ends and beyond, where the sensor stage stays first.
            (2, middle(0) - 1.0, Some((2, 0))),
            (2, 0.0, Some((2, 0))),
            (2, -5000.0, Some((2, 0))),
            (1, middle(3) + 1.0, Some((1, 3))),
            (1, 5000.0, Some((1, 3))),
            // Past the middle of one neighbor, and then of the next.
            (1, middle(2) + 1.0, Some((1, 2))),
            (1, middle(2) - 1.0, None),
            (1, middle(0) + 1.0, None),
            (1, middle(0) - 1.0, Some((1, 0))),
            (0, middle(1) + 1.0, Some((0, 1))),
            (3, middle(2) - 1.0, Some((3, 2))),
        ] {
            assert_eq!(dragged(edit, to).target(4), expected, "{edit} to {to}");
        }
        // The only one of its chain.
        assert_eq!(dragged(0, 5000.0).target(1), None);
    }

    #[test]
    fn test_target_needs_a_real_movement() {
        let mut drag = Drag::new(1, middle(1) + 60.0);
        drag.hold(middle(1) + 64.0);
        assert!(!drag.has_moved() && drag.landing(4).is_none() && drag.target(4).is_none());
        drag.hold(middle(1));
        // It is dragged now, and would land on either side of itself, which is its own place.
        assert!(drag.landing(4).is_some() && drag.target(4).is_none());
        drag.hold(middle(1) + 60.0);
        assert_eq!(drag.landing(4), Some((1, 2)));
        assert_eq!(drag.target(4), None);
    }

    #[test]
    fn test_show_scrolls_no_further_than_needed() {
        let mut scroll = Scroll::default();
        scroll.resize(500.0);
        // Everything fits, or the step is visible already.
        scroll.show(Step::Edit(0), 1);
        scroll.show(Step::Edit(1), 20);
        assert_eq!(scroll.take_wanted(), None);
        scroll.show(Step::Edit(4), 20);
        assert_eq!(scroll.take_wanted(), Some(start(Step::Edit(5)) - 500.0));
        assert_eq!(scroll.take_wanted(), None);
        scroll.show(Step::SensorStage, 20);
        assert_eq!(scroll.take_wanted(), Some(0.0));
        // The last with what follows it.
        scroll.show(Step::Edit(19), 20);
        assert_eq!(scroll.take_wanted(), Some(length(20) - 500.0));
        // A chain that became shorter.
        scroll.show(Step::Edit(0), 1);
        assert_eq!(scroll.take_wanted(), Some(0.0));
        // Less room than a step needs.
        scroll.resize(50.0);
        scroll.show(Step::Edit(2), 20);
        assert_eq!(scroll.take_wanted(), Some(start(Step::Edit(2)) - GAP));
    }

    #[test]
    fn test_place_follows_a_strip_that_has_become_shorter() {
        let mut scroll = Scroll::default();
        scroll.resize(500.0);
        scroll.moved_to(900.0);
        assert_eq!(scroll.place(10.0, 20), 910.0);
        assert_eq!(scroll.place(10.0, 5), length(5) - 500.0 + 10.0);
        assert_eq!(scroll.place(10.0, 0), 10.0);
    }

    #[test]
    fn test_pull_scrolls_at_the_ends_only_and_stops_there() {
        let mut scroll = Scroll::default();
        scroll.resize(500.0);
        // Already at the start, and in the middle.
        assert!(!scroll.pull(0.0, 0.1, 20));
        assert!(!scroll.pull(250.0, 0.1, 20));
        assert_eq!(scroll.take_wanted(), None);
        // The movement that starts it takes no time.
        assert!(scroll.pull(500.0, 0.0, 20));
        assert_eq!(scroll.take_wanted(), None);
        assert!(scroll.pull(500.0, 0.1, 20));
        assert_eq!(scroll.take_wanted(), Some(120.0));
        assert_eq!(scroll.place(500.0, 20), 620.0);
        // Slower further in, and no faster outside the window.
        assert!(scroll.pull(476.0, 0.1, 20));
        assert_eq!(scroll.take_wanted(), Some(180.0));
        assert!(scroll.pull(-300.0, 0.1, 20));
        assert_eq!(scroll.take_wanted(), Some(60.0));
        assert!(!scroll.pull(900.0, 60.0, 20));
        assert_eq!(scroll.take_wanted(), Some(length(20) - 500.0));
        // Everything fits.
        assert!(!scroll.pull(500.0, 1.0, 0));
    }
}
