//! The guide of a compose edit: that choosing one changes nothing but the lines, and which one a new edit gets.

use editor_core::compose::{Compose, Direction, Guide, Quadrant, Spiral};
use editor_core::edit::{Edit, EditKind};

use super::compose::{
    apply_edits, compose, edits, exposure_of, photo_of, select, turned, with_state,
};
use super::composing::{
    INSIDE, Tested, can_undo, drag, edit_at, part, shown_photo, view, with, with_all,
};
use super::wipe::work_off;
use super::*;
use crate::kinds::NewEdit;
use crate::numbers::Number;

const SPIRAL: Guide = Guide::GoldenRatio(Some(Spiral {
    quadrant: Quadrant::UpperLeft,
    direction: Direction::Counterclockwise,
    stretched: false,
}));

fn with_guide(guide: Guide) -> Edit {
    Edit::new(EditKind::Compose(Compose::default().with_guide(guide)))
}

fn photo(state: &State) -> Result<&PhotoState, &'static str> {
    Ok(state.editing().ok_or("no project")?.state())
}

/// The guide of the edit that is added now. The edit is removed again, with undo.
fn guide_of_a_new_edit(state: &mut State) -> Result<Guide, Box<dyn StdError>> {
    state.handle(Event::EditAdded(NewEdit::Compose));
    work_off(state)?;
    let guide = edit_at(state, edits(state)?.len() - 1)?.guide();
    assert_eq!(view(state)?.guide, guide);
    state.handle(Event::Undo);
    work_off(state)?;
    Ok(guide)
}

#[test]
fn test_choosing_a_guide_is_saved_and_undone_and_makes_no_image() -> Tested {
    let mut state = with(turned(10.0, [36.0, 24.0], [30.0, 20.0])?, 2)?;
    let before = shown_photo(&state)?.pictures;
    let frame = view(&state)?.frame;
    let strip = |state: &State| state.strip().map(|strip| format!("{:?}", strip.steps));
    let steps = strip(&state);
    assert_eq!(view(&state)?.guide, Guide::GoldenRatio(None));
    let guides = [Guide::Thirds, SPIRAL, Guide::None];
    for guide in guides {
        state.handle(Event::GuideChosen(guide));
        assert_eq!(work_off(&mut state)?, ["save"], "{guide:?}");
        assert_eq!(view(&state)?.guide, guide);
        assert_eq!(edit_at(&state, 1)?.guide(), guide);
        assert_eq!(photo(&state)?.last_guide, Some(guide));
        assert_eq!(view(&state)?.frame, frame);
        assert_eq!(strip(&state), steps);
        let now = shown_photo(&state)?.pictures;
        assert!(Arc::ptr_eq(&now[0].right, &before[0].right));
    }
    // The same one again is no change.
    state.handle(Event::GuideChosen(Guide::None));
    assert!(work_off(&mut state)?.is_empty());
    for guide in [SPIRAL, Guide::Thirds] {
        state.handle(Event::Undo);
        assert_eq!(work_off(&mut state)?, ["save"]);
        assert_eq!(view(&state)?.guide, guide);
        assert_eq!(photo(&state)?.last_guide, Some(guide));
    }
    state.handle(Event::Undo);
    assert_eq!(photo(&state)?.last_guide, None);
    assert!(!can_undo(&state));
    state.handle(Event::Redo);
    assert_eq!(view(&state)?.guide, Guide::Thirds);
    assert_eq!(photo(&state)?.last_guide, Some(Guide::Thirds));
    Ok(())
}

#[test]
fn test_choosing_a_guide_leaves_a_proposed_frame_waiting() -> Tested {
    let mut state = with(compose("1:1")?, 2)?;
    assert!(view(&state)?.is_proposal);
    state.handle(Event::GuideChosen(Guide::Diagonals));
    assert_eq!(work_off(&mut state)?, ["save"]);
    let waiting = view(&state)?;
    assert!(waiting.is_proposal);
    assert_eq!(waiting.guide, Guide::Diagonals);
    assert_eq!(edit_at(&state, 1)?.placed(), None);
    state.handle(Event::FrameUsed);
    assert_eq!(edit_at(&state, 1)?.guide(), Guide::Diagonals);
    Ok(())
}

#[test]
fn test_guide_stays_while_the_frame_is_dragged_and_the_photo_turned() -> Tested {
    let edit = turned(0.0, [36.0, 24.0], [30.0, 20.0])?;
    let mut state = with(edit, 2)?;
    state.handle(Event::GuideChosen(Guide::Thirds));
    drag(&mut state, INSIDE, [5.0, 3.0]);
    let moved = view(&state)?;
    assert_eq!(
        (moved.frame, moved.guide),
        (Some(part(26, 17, 30, 20)), Guide::Thirds)
    );
    state.handle(Event::StraighteningToggled);
    state.handle(Event::NumberMoved(Number::Angle, 7.0));
    work_off(&mut state)?;
    let turning = view(&state)?;
    assert!(turning.is_turning && turning.pivot.is_some());
    assert_eq!(turning.guide, Guide::Thirds);
    // A skipped edit has no frame to draw it in, but keeps it, and another can be chosen.
    state.handle(Event::AdjustmentFinished);
    state.handle(Event::EditEnabled(false));
    state.handle(Event::GuideChosen(SPIRAL));
    work_off(&mut state)?;
    assert_eq!(view(&state)?.frame, None);
    state.handle(Event::EditEnabled(true));
    work_off(&mut state)?;
    assert_eq!(view(&state)?.guide, SPIRAL);
    Ok(())
}

#[test]
fn test_new_compose_edit_has_the_guide_last_used_also_after_opening_again() -> Tested {
    for guide in [SPIRAL, Guide::None] {
        let mut state = with(with_guide(Guide::Thirds), 2)?;
        state.handle(Event::GuideChosen(guide));
        state.handle(Event::EditRemoved);
        work_off(&mut state)?;
        assert!(!photo(&state)?.chain.has_compose());
        // That a project's file keeps the state is tested where it is written.
        let saved = photo(&state)?.clone();
        assert_eq!(saved.last_guide, Some(guide));
        let mut again = with_state(photo_of(72, 48, (3, 2))?, saved)?;
        assert_eq!(guide_of_a_new_edit(&mut again)?, guide);
        // Other edits and a skipped compose edit change nothing about it.
        state.handle(Event::Undo);
        state.handle(Event::EditEnabled(false));
        assert_eq!(guide_of_a_new_edit(&mut state)?, guide);
    }
    Ok(())
}

#[test]
fn test_new_compose_edit_has_the_guide_of_the_preset_if_none_was_chosen() -> Tested {
    let mut state = with_all(vec![exposure_of(0.5)?], 1)?;
    assert_eq!(guide_of_a_new_edit(&mut state)?, Guide::GoldenRatio(None));
    apply_edits(&mut state, vec![with_guide(Guide::CenterLines)])?;
    assert_eq!(photo(&state)?.last_guide, None);
    assert_eq!(guide_of_a_new_edit(&mut state)?, Guide::CenterLines);
    // It stays when its edit is removed, and is forgotten again with that step.
    select(&mut state, 1)?;
    state.handle(Event::EditRemoved);
    assert_eq!(guide_of_a_new_edit(&mut state)?, Guide::CenterLines);
    state.handle(Event::Undo);
    assert_eq!(photo(&state)?.last_guide, None);
    // A chosen one goes before that of a later preset, whose own edit has its guide all the same.
    state.handle(Event::GuideChosen(SPIRAL));
    apply_edits(&mut state, vec![with_guide(Guide::Thirds)])?;
    assert_eq!(edit_at(&state, 0)?.guide(), Guide::Thirds);
    assert_eq!(guide_of_a_new_edit(&mut state)?, SPIRAL);
    state.handle(Event::Undo);
    assert_eq!(edit_at(&state, 0)?.guide(), SPIRAL);
    Ok(())
}
