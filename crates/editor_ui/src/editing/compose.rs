//! Changing the compose edit that is in use, as the pointer, the menu, the field and the buttons ask for it. What becomes of its
//! frame is for `editor_core::placing` to say.

use editor_core::compose::{ChosenRatio, Compose, Guide, Ratio};
use editor_core::placing::{Grip, Placing};
use editor_core::state::Step;

use super::{Editing, Field};
use crate::numbers;

/// The frame, or a part of it, that the pointer holds.
#[derive(Debug, Clone, Copy)]
pub(super) struct HeldFrame {
    /// The edit when the pointer was pressed. Each movement is worked out from that, so that going back gives it again.
    start: Placing,
    grip: Grip,
    /// Where the pointer was pressed, in pixels of the picture.
    at: [f64; 2],
}

impl Editing {
    /// The compose edit in use, in its place in the chain. `None` if the selected step is another.
    pub fn placing(&self) -> Option<Placing> {
        let Step::Edit(at) = self.selected else {
            return None;
        };
        Placing::new(&self.state.chain, at, &self.framing)
    }

    /// Shows this compose edit in place of the selected one.
    pub(super) fn show_compose(&mut self, edit: Compose) {
        numbers::set_compose(&mut self.state, self.selected, edit);
    }

    /// The pointer takes hold of this part of the frame, at this place of the picture.
    pub fn press_frame(&mut self, grip: Grip, at: [f64; 2]) {
        self.settle();
        let is_applied = self.selected_edit().is_some_and(|edit| edit.enabled);
        let placing = self.placing().filter(|_| is_applied);
        self.frame = placing.map(|start| HeldFrame { start, grip, at });
    }

    /// The pointer moved there, with what it holds of the frame.
    pub fn drag_frame(&mut self, [x, y]: [f64; 2]) {
        if let Some(HeldFrame { start, grip, at }) = self.frame {
            self.is_moving = true;
            self.show_compose(start.dragged(grip, [x - at[0], y - at[1]]));
        }
    }

    /// The pointer lets go of the frame, which finishes the change.
    pub fn drop_frame(&mut self) {
        if self.frame.is_some() {
            self.finish();
        }
    }

    /// Gives the frame that the pointer holds back its place and size from before. Gives whether the pointer held any.
    pub fn cancel_frame(&mut self) -> bool {
        let held = self.frame.take();
        if let Some(held) = held {
            self.is_moving = false;
            self.show_compose(*held.start.edit());
        }
        held.is_some()
    }

    /// Whether the pointer holds the frame.
    pub fn is_holding_frame(&self) -> bool {
        self.frame.is_some()
    }

    /// Changes the compose edit in use as one step that can be undone, if that changes it.
    fn change_compose(&mut self, change: impl FnOnce(&Placing) -> Compose) {
        self.settle();
        if let Some(placing) = self.placing() {
            self.show_compose(change(&placing));
            self.finish();
        }
    }

    /// Places the frame that is proposed.
    pub fn use_frame(&mut self) {
        self.change_compose(Placing::accepted);
    }

    /// Gives the frame this ratio.
    pub fn choose_ratio(&mut self, ratio: Ratio) {
        self.change_compose(|placing| placing.with_ratio(ratio));
    }

    /// Makes a lying frame stand, or a standing one lie.
    pub fn swap_ratio(&mut self) {
        self.change_compose(Placing::swapped);
    }

    /// Shows this guide, which is then the last one used on the photo. That does not change the image, so a frame that is only proposed
    /// stays so.
    pub fn choose_guide(&mut self, guide: Guide) {
        self.settle();
        let placing = self.placing();
        let edit = placing.map(|placing| *placing.edit());
        if let Some(edit) = edit.filter(|edit| edit.guide() != guide) {
            self.show_compose(edit.with_guide(guide));
            self.state.last_guide = Some(guide);
            self.finish();
        }
    }

    /// Turns the photo and its frame by 90 degrees.
    pub fn turn_quarter(&mut self, clockwise: bool) {
        self.change_compose(|placing| placing.quarter_turned(clockwise));
    }

    /// The field of the ratio now holds this.
    pub fn type_ratio(&mut self, text: String) {
        self.type_in(Field::Ratio, text);
    }

    /// What the field of the ratio shows when nothing was typed: a ratio of two numbers.
    pub(super) fn shown_ratio(&self) -> String {
        match self.placing().map(|placing| placing.edit().ratio()) {
            Some(ratio @ Ratio::Of(_)) => ratio.to_string(),
            _ => String::new(),
        }
    }

    /// What the field of the ratio shows.
    pub fn ratio_text(&self) -> String {
        self.field_text(Field::Ratio)
    }

    /// What is wrong with the ratio that the user entered, if anything.
    pub fn ratio_problem(&self) -> Option<String> {
        self.is_wrong(Field::Ratio).then(|| {
            format!(
                "Enter two whole numbers from 1 to {}, such as 7:5. Neither may be more than {} times the other.",
                ChosenRatio::MAX,
                ChosenRatio::MAX_STRETCH
            )
        })
    }

    /// Gives the frame the ratio that was typed. `None` if it is none.
    pub(super) fn set_ratio(&mut self, text: &str) -> Option<()> {
        // Spaces do not make it another.
        let text: String = text.split_whitespace().collect();
        let ratio = ChosenRatio::parse(&text)?;
        let edit = self.placing()?.with_ratio(Ratio::Of(ratio));
        self.show_compose(edit);
        Some(())
    }
}
