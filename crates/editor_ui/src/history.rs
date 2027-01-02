//! What the user can undo and redo.

use editor_core::state::{State, Step};

/// The changes of one photo since it was opened. Export settings are not part of it.
#[derive(Debug, Default)]
pub struct History {
    /// What can be undone, the newest last.
    done: Vec<Change>,
    /// What can be redone, the change undone last at the end.
    undone: Vec<Change>,
}

/// One change, seen from one of its sides.
#[derive(Debug)]
struct Change {
    /// The photo's state on the other side.
    other: State,
    /// The step to select once the change is undone.
    before: Step,
    /// The step to select once it is redone.
    after: Step,
}

impl History {
    /// Takes in a change from this state, which ends what could be redone. `before` and `after` are the steps to select
    /// once it is undone and redone.
    pub fn add(&mut self, from: State, before: Step, after: Step) {
        self.undone.clear();
        self.done.push(Change {
            other: from,
            before,
            after,
        });
    }

    /// Takes the last change back in this state. Gives the step to select, or `None` if there is no change.
    pub fn undo(&mut self, state: &mut State) -> Option<Step> {
        let change = self.done.pop()?.swapped(state);
        let step = change.before;
        self.undone.push(change);
        Some(step)
    }

    /// Makes the change that was undone last again. Gives the step to select, or `None` if there is no such change.
    pub fn redo(&mut self, state: &mut State) -> Option<Step> {
        let change = self.undone.pop()?.swapped(state);
        let step = change.after;
        self.done.push(change);
        Some(step)
    }

    /// Whether there is anything to undo.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is anything to redo.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }
}

impl Change {
    /// Brings the state to the other side of the change, and gives the change as seen from there. The export settings stay.
    fn swapped(mut self, state: &mut State) -> Self {
        self.other.export = state.export;
        std::mem::swap(&mut self.other, state);
        self
    }
}
