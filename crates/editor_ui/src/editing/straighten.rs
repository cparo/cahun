//! Straightening: turning the photo around a pivot with the protractor, or with the slider while that is shown. What becomes of the
//! frame is for `editor_core::placing` to say.

use editor_core::compose::Compose;
use editor_core::placing::Placing;

use super::Editing;
use crate::compose_view::Hand;
use crate::numbers::Number;

/// Whether straightening is on, and what goes on meanwhile. None of it is saved or can be undone, but for what it does to the edit.
#[derive(Debug, Default)]
pub(super) struct Straightening {
    is_on: bool,
    /// The pivot, as a place in the whole upright photo. Until the photo is turned around it or the user moves it, it is `None`, and in the
    /// middle of the frame.
    pivot: Option<[f64; 2]>,
    /// The movement that changes the angle, if there is one.
    turn: Option<Turn>,
    /// The pivot when the pointer took hold of it, and where that was, both in the photo. `None` if it does not hold the pivot.
    moved: Option<([f64; 2], [f64; 2])>,
}

/// A movement of the slider or the pointer that turns the photo.
#[derive(Debug, Clone, Copy)]
struct Turn {
    /// The edit before. Each movement is worked out from that, so that going back gives it again.
    start: Placing,
    /// The place in the photo that stays where it is seen: the pivot, or the middle of the frame while straightening is off.
    pivot: [f64; 2],
    /// Whether that is the pivot.
    is_around: bool,
    /// Where the pointer was pressed, counted from the pivot. `None` for the slider.
    from: Option<[f64; 2]>,
}

impl Turn {
    /// The edit at this angle.
    fn at(&self, angle: f32) -> Option<Compose> {
        let turned = if self.is_around {
            self.start.turned_around(self.pivot, angle)
        } else {
            self.start.with_angle(angle)
        };
        turned.ok()
    }
}

impl Straightening {
    /// The control or the pointer lets go of everything.
    pub(super) fn let_go(&mut self) {
        self.turn = None;
        self.moved = None;
    }

    /// The photo turns around this pivot from now on, until the user moves it.
    fn keep_pivot(&mut self, turn: &Turn) {
        if turn.is_around {
            self.pivot = Some(turn.pivot);
        }
    }
}

impl Editing {
    /// Turns straightening on, with the pivot in the middle of the frame, or off.
    pub fn toggle_straightening(&mut self) {
        self.settle();
        let is_on = !self.is_straightening();
        self.straightening = Straightening::default();
        self.straightening.is_on = is_on;
    }

    /// Whether the protractor is shown. A compose edit that is skipped has none.
    pub fn is_straightening(&self) -> bool {
        let is_applied = self.selected_edit().is_some_and(|edit| edit.enabled);
        self.straightening.is_on && is_applied && self.placing().is_some()
    }

    /// The pivot, as a place in the whole upright photo. `None` while straightening is off.
    pub fn pivot(&self) -> Option<[f64; 2]> {
        let placing = self.placing().filter(|_| self.is_straightening())?;
        // An edit before this one can have changed what there is of the photo.
        let pivot = self.straightening.pivot;
        Some(pivot.map_or_else(|| placing.middle(), |pivot| placing.nearest(pivot)))
    }

    /// The place in the photo that stays where it is seen while the angle changes. `None` if no compose edit is in use.
    pub fn still_place(&self) -> Option<[f64; 2]> {
        if let Some(turn) = &self.straightening.turn {
            return Some(turn.pivot);
        }
        self.pivot().or_else(|| Some(self.placing()?.middle()))
    }

    /// Whether the slider or the pointer is turning the photo.
    pub fn is_turning(&self) -> bool {
        self.straightening.turn.is_some()
    }

    /// Whether the pointer holds the protractor.
    pub fn is_holding_protractor(&self) -> bool {
        let Straightening { turn, moved, .. } = &self.straightening;
        turn.is_some_and(|turn| turn.from.is_some()) || moved.is_some()
    }

    /// A turn from the edit as it is now.
    fn new_turn(&self, from: Option<[f64; 2]>) -> Option<Turn> {
        let start = self.placing()?;
        let pivot = self.pivot();
        Some(Turn {
            start,
            pivot: pivot.unwrap_or_else(|| start.middle()),
            is_around: pivot.is_some(),
            from,
        })
    }

    /// The pointer takes hold of the protractor here: to turn the photo, at this place counted from the pivot in any unit, or to move the
    /// pivot, at this place in the photo.
    pub fn press_protractor(&mut self, hand: Hand, at: [f64; 2]) {
        self.settle();
        let Some(pivot) = self.pivot() else {
            return;
        };
        match hand {
            Hand::Turn => {
                self.straightening.turn = self.new_turn(Some(at));
                if let Some(turn) = self.straightening.turn {
                    self.straightening.keep_pivot(&turn);
                }
            }
            Hand::Pivot => self.straightening.moved = Some((pivot, at)),
        }
    }

    /// The pointer moved there, with what it holds of the protractor.
    pub fn drag_protractor(&mut self, hand: Hand, at: [f64; 2]) {
        let Straightening { turn, moved, .. } = self.straightening;
        match (hand, turn, moved) {
            (Hand::Turn, Some(turn), _) => {
                // On the pivot itself, the last angle stays.
                let edit = turn
                    .from
                    .and_then(|from| turn.start.turned_by(turn.pivot, from, at));
                if let Some(edit) = edit {
                    self.is_moving = true;
                    self.show_compose(edit);
                }
            }
            (Hand::Pivot, _, Some((start, from))) => {
                let pivot = [0, 1].map(|axis| start[axis] + at[axis] - from[axis]);
                let pivot = self.placing().map(|placing| placing.nearest(pivot));
                self.straightening.pivot = pivot.or(self.straightening.pivot);
            }
            _ => {}
        }
    }

    /// The pointer lets go of the protractor, which finishes a turn.
    pub fn drop_protractor(&mut self) {
        if self.is_holding_protractor() {
            self.finish();
        }
    }

    /// Gives back the angle and the frame, or the pivot, from before the pointer took hold of the protractor. Gives whether it held it.
    pub fn cancel_protractor(&mut self) -> bool {
        let is_held = self.is_holding_protractor();
        if is_held {
            if let Some(turn) = self.straightening.turn {
                self.is_moving = false;
                self.show_compose(*turn.start.edit());
            }
            if let Some((start, _)) = self.straightening.moved {
                self.straightening.pivot = Some(start);
            }
            self.straightening.let_go();
        }
        is_held
    }

    /// Changes this number with `set`. If it is the angle, the photo turns around the pivot, if one is shown. With `is_movement`, it goes on
    /// turning from where it was until the control is let go. `None` if the number is not allowed.
    pub(super) fn set_number(
        &mut self,
        number: Number,
        is_movement: bool,
        set: impl FnOnce(&mut Self) -> Option<()>,
    ) -> Option<()> {
        let held = self.straightening.turn;
        let turn = (number == Number::Angle).then(|| held.or_else(|| self.new_turn(None)));
        let turn = turn.flatten();
        set(self)?;
        if let (Some(turn), Some(placing)) = (turn, self.placing()) {
            if let Some(edit) = turn.at(placing.edit().angle()) {
                self.show_compose(edit);
            }
            self.straightening.keep_pivot(&turn);
            self.straightening.turn = is_movement.then_some(turn);
        }
        Some(())
    }
}
