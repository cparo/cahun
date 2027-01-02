//! Changing the tone curve whose controls are shown, as the pointer, the keyboard and the switches ask for it.

use editor_core::tone_curve::ToneCurve;

use super::Editing;
use crate::curve_changes;
use crate::curve_pointer::{Hold, Place};
use crate::numbers;

impl Editing {
    /// The tone curve whose controls are shown, if the selected step is one.
    pub fn curve(&self) -> Option<&ToneCurve> {
        numbers::curve(&self.state, self.selected)
    }

    /// The selected point of that curve, if any.
    pub fn point(&self) -> Option<usize> {
        self.point
    }

    /// Selects no point any more.
    pub fn deselect_point(&mut self) {
        self.point = None;
    }

    /// Whether the pointer holds a point or a handle of the curve.
    pub fn is_holding_curve(&self) -> bool {
        self.hold.is_some()
    }

    /// Shows this curve in place of the selected one.
    fn show_curve(&mut self, curve: ToneCurve) {
        numbers::set_curve(&mut self.state, self.selected, curve);
    }

    /// The pointer is pressed at this place of the curve's grid. That selects the point there, or adds one to the
    /// curve, and takes hold of it. Anywhere else, no point is selected any more.
    pub fn press_curve(&mut self, at: Place) {
        self.settle();
        let Some(curve) = self.curve() else {
            return;
        };
        let hold = Hold::new(curve, self.point, at);
        let added = hold.as_ref().map(Hold::start);
        let added = added.filter(|start| *start != curve).cloned();
        self.point = hold.as_ref().map(Hold::point);
        if let Some(added) = added {
            // Adding a point and dragging it in one go is one change.
            self.is_moving = true;
            self.show_curve(added);
        }
        self.hold = hold;
    }

    /// The pointer moved there, with what it holds of the curve.
    pub fn drag_curve(&mut self, at: Place) {
        if let Some(curve) = self.hold.as_mut().and_then(|hold| hold.moved_to(at)) {
            self.is_moving = true;
            self.show_curve(curve);
        }
    }

    /// The pointer lets go of the curve, which finishes the change.
    pub fn drop_curve(&mut self) {
        if self.hold.is_some() {
            self.finish();
        }
    }

    /// Gives the curve that the pointer holds the shape it had before. A point that was just added is gone again. Gives
    /// whether the pointer held any.
    pub fn cancel_curve(&mut self) -> bool {
        let is_held = self.hold.take().is_some();
        if is_held {
            self.is_moving = false;
            let count = self.curve().map(|curve| curve.points().len());
            self.state = self.finished.clone();
            self.keep_point_if(count);
        }
        is_held
    }

    /// Selects no point any more, unless the curve still has as many as this. Otherwise the same number could now mean
    /// another one.
    pub(super) fn keep_point_if(&mut self, count: Option<usize>) {
        if self.curve().map(|curve| curve.points().len()) != count {
            self.point = None;
        }
    }

    /// Changes the selected curve and its selected point as one step that can be undone, if `change` gives a curve.
    fn change_curve(&mut self, change: impl FnOnce(&ToneCurve, usize) -> Option<ToneCurve>) {
        self.settle();
        let changed = self.curve().zip(self.point);
        if let Some(curve) = changed.and_then(|(curve, point)| change(curve, point)) {
            self.show_curve(curve);
            self.finish();
        }
    }

    /// Removes the selected point, and selects the one that takes its place. An end of the curve stays.
    pub fn remove_point(&mut self) {
        self.change_curve(curve_changes::remove_point);
    }

    /// Splits the handles of the selected point, or joins them.
    pub fn split_handles(&mut self, split: bool) {
        self.change_curve(if split {
            curve_changes::split_handles
        } else {
            curve_changes::join_handles
        });
    }

    /// Lets the selected curve fall, or no longer. Nothing happens if it falls now.
    pub fn allow_falling(&mut self, allowed: bool) {
        self.settle();
        let curve = self.curve();
        if let Some(curve) = curve.and_then(|curve| curve_changes::allow_falling(curve, allowed)) {
            self.show_curve(curve);
            self.finish();
        }
    }

    /// Whether [`delete`](Self::delete) would do anything. It does nothing to an end of a curve.
    pub fn can_delete(&self) -> bool {
        match (self.curve(), self.point) {
            (Some(curve), Some(point)) => curve_changes::is_between(curve, point),
            _ => self.selected_edit().is_some(),
        }
    }

    /// Removes the selected point of a curve, or else the selected edit.
    pub fn delete(&mut self) {
        if self.point.is_some() {
            self.remove_point();
        } else {
            self.remove_edit();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::sync::Arc;

    use editor_core::edit::{Edit, EditKind};
    use editor_core::state::{State, Step};
    use editor_core::tone_curve::Position;

    use super::*;
    use crate::curve_changes::Side;
    use crate::curve_pointer::{STOP, handle_place, outline, place};
    use crate::editing::tests::{NoProject, framing};
    use crate::numbers::Number;

    /// A project with the starting chain, whose curve is selected.
    fn editing() -> Editing {
        let state = State::starting(0.72);
        Editing::new(
            Arc::new(NoProject("a.cahun")),
            state,
            None,
            framing(),
            Step::Edit(1),
        )
    }

    fn curve(editing: &Editing) -> Result<ToneCurve, &'static str> {
        editing.curve().cloned().ok_or("no curve")
    }

    /// Where this point is now.
    fn point_at(editing: &Editing, point: usize) -> Result<Place, &'static str> {
        Ok(place(curve(editing)?.points()[point].at))
    }

    fn click(editing: &mut Editing, at: Place) {
        editing.press_curve(at);
        editing.drop_curve();
    }

    /// Drags from one place to another, with a few movements.
    fn drag(editing: &mut Editing, from: Place, (right, down): (f32, f32)) {
        editing.press_curve(from);
        for share in [0.3, 1.4, 0.8, 1.0] {
            editing.drag_curve((from.0 + share * right, from.1 + share * down));
            assert!(editing.is_moving());
        }
        editing.drop_curve();
        assert!(!editing.is_moving());
    }

    /// Checks that one step back gives this curve, that nothing is left to undo then, and that one step forth gives the
    /// changed one again.
    fn check_one_step(editing: &mut Editing, before: &ToneCurve) -> Result<(), Box<dyn Error>> {
        let after = curve(editing)?;
        assert_ne!(after, *before);
        editing.undo();
        assert_eq!(curve(editing)?, *before);
        assert!(!editing.can_undo());
        editing.redo();
        assert_eq!(curve(editing)?, after);
        editing.undo();
        Ok(())
    }

    #[test]
    fn test_selecting_and_undoing_change_no_number() -> Result<(), Box<dyn Error>> {
        for room in [0.72, 1.72] {
            let state = State::starting(room);
            let mut editing = Editing::new(
                Arc::new(NoProject("")),
                state.clone(),
                None,
                framing(),
                Step::Edit(1),
            );
            for point in 0..4 {
                let (x, y) = point_at(&editing, point)?;
                click(&mut editing, (x + 2.0, y - 1.0));
                assert_eq!(editing.point(), Some(point));
            }
            editing.deselect_point();
            editing.select(Step::Edit(0));
            editing.select(Step::Edit(1));
            editing.allow_falling(false);
            assert!(editing.state() == &state && !editing.is_unsaved() && !editing.can_undo());
            let from = point_at(&editing, 1)?;
            drag(&mut editing, from, (10.0, 10.0));
            editing.undo();
            assert!(*editing.state() == state);
        }
        Ok(())
    }

    #[test]
    fn test_one_drag_is_one_step_to_undo() -> Result<(), Box<dyn Error>> {
        let mut editing = editing();
        let before = curve(&editing)?;
        let from = point_at(&editing, 1)?;
        drag(&mut editing, from, (-STOP, -STOP));
        let moved = curve(&editing)?;
        assert_eq!(moved.points()[1].at, Position::new(-5.5, -4.45));
        // Only this point changed.
        assert_eq!(moved.points()[2..], before.points()[2..]);
        check_one_step(&mut editing, &before)?;
        // It stays selected, so its handle can be dragged.
        assert_eq!(editing.point(), Some(1));
        let handle = handle_place(&before.points()[1], Side::Right).ok_or("no handle")?;
        drag(&mut editing, handle, (STOP, 0.0));
        check_one_step(&mut editing, &before)?;
        // A point that is added and dragged at once.
        let on_curve = outline(&before)[20];
        drag(&mut editing, on_curve, (0.0, -STOP));
        assert_eq!(curve(&editing)?.points().len(), 5);
        check_one_step(&mut editing, &before)?;
        assert_eq!(editing.point(), None);
        click(&mut editing, on_curve);
        assert_eq!(editing.point(), Some(1));
        check_one_step(&mut editing, &before)?;
        // Dragged back to where it was, nothing changed.
        editing.press_curve(from);
        editing.drag_curve((from.0 + 50.0, from.1));
        editing.drag_curve(from);
        editing.drop_curve();
        assert_eq!(curve(&editing)?, before);
        Ok(())
    }

    #[test]
    fn test_cancel_curve_gives_the_old_curve_back() -> Result<(), Box<dyn Error>> {
        let mut editing = editing();
        let before = curve(&editing)?;
        for (from, point) in [
            (point_at(&editing, 1)?, Some(1)),
            (outline(&before)[20], None),
        ] {
            editing.press_curve(from);
            editing.drag_curve((from.0 + 50.0, from.1 + 9.0));
            assert_ne!(curve(&editing)?, before);
            assert!(editing.cancel_curve());
            assert_eq!((curve(&editing)?, editing.point()), (before.clone(), point));
            // The pointer is still down.
            editing.drag_curve((from.0 + 70.0, from.1));
            editing.drop_curve();
            assert!(curve(&editing)? == before && !editing.can_undo());
            assert!(!editing.cancel_curve());
        }
        Ok(())
    }

    #[test]
    fn test_delete_removes_the_selected_point_and_only_without_one_the_edit()
    -> Result<(), Box<dyn Error>> {
        let mut editing = editing();
        let before = curve(&editing)?;
        // An end stays, and so does the edit.
        for end in [0, 3] {
            let at = point_at(&editing, end)?;
            click(&mut editing, at);
            assert!(!editing.can_delete());
            editing.delete();
            assert!(curve(&editing)? == before && !editing.can_undo());
        }
        let at = point_at(&editing, 2)?;
        click(&mut editing, at);
        assert!(editing.can_delete());
        editing.delete();
        let after = curve(&editing)?;
        assert_eq!(after.points().len(), 3);
        // The next one has its place now.
        assert_eq!(
            (editing.point(), after.points()[2].at),
            (Some(2), before.points()[3].at)
        );
        check_one_step(&mut editing, &before)?;
        editing.deselect_point();
        assert!(editing.can_delete());
        editing.delete();
        assert!(editing.curve().is_none());
        assert_eq!(editing.state().chain.edits.len(), 1);
        Ok(())
    }

    #[test]
    fn test_handles_are_split_and_joined() -> Result<(), Box<dyn Error>> {
        let mut editing = editing();
        let before = curve(&editing)?;
        editing.split_handles(true);
        assert_eq!(curve(&editing)?, before);
        let at = point_at(&editing, 1)?;
        click(&mut editing, at);
        editing.split_handles(true);
        assert!(curve(&editing)?.points()[1].split);
        check_one_step(&mut editing, &before)?;
        editing.redo();
        // Splitting alone moves nothing, so joining gives the same curve again.
        editing.split_handles(false);
        assert_eq!(curve(&editing)?, before);
        Ok(())
    }

    #[test]
    fn test_removing_an_edit_selects_no_point_of_the_next_curve() {
        let mut editing = editing();
        let second = EditKind::ToneCurve(ToneCurve::default());
        editing.add_edit(Edit::new(second));
        editing.select(Step::Edit(1));
        click(&mut editing, place(Position::new(4.0, 0.0)));
        editing.remove_edit();
        assert_eq!(editing.curve(), Some(&ToneCurve::default()));
        assert_eq!(editing.point(), None);
    }

    #[test]
    fn test_typed_value_goes_to_the_point_that_was_selected() -> Result<(), Box<dyn Error>> {
        let mut editing = editing();
        let second = point_at(&editing, 1)?;
        click(&mut editing, second);
        editing.type_number(Number::PointOutput, "-5".to_owned());
        let third = point_at(&editing, 2)?;
        click(&mut editing, third);
        assert_eq!(curve(&editing)?.points()[1].at, Position::new(-4.5, -5.0));
        assert_eq!(editing.text(Number::PointOutput), "0");
        // White is flat there, so what is before it cannot be higher.
        click(&mut editing, second);
        editing.type_number(Number::PointOutput, "1".to_owned());
        editing.enter_typed();
        let problem = editing.problem_with(Number::PointOutput);
        assert!(problem.is_some_and(|problem| problem.contains(" to 0")));
        Ok(())
    }
}
