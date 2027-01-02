//! Selecting steps, changing the chain in the strip, and undoing that.

use editor_core::edit::{Edit, EditChain};

use super::*;
use crate::kinds::NewEdit;

/// A window with this state in the project `a.cahun`, developed, whose strip shows about seven steps.
fn with_state(start: PhotoState) -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(6.0, 6.0));
    state.handle(Event::StripRoom(1000.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", start)?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    assert!(reduce(&mut state)?.is_empty());
    state.handle(Event::WarningsDismissed);
    Ok((state, id))
}

/// The same with the starting chain.
fn with_project() -> Result<(State, PhotoId), Box<dyn StdError>> {
    with_state(PhotoState::starting(0.72))
}

/// The edits of the open project.
fn edits(state: &State) -> Vec<Edit> {
    let editing = state.editing();
    editing.map_or(Vec::new(), |editing| editing.state().chain.edits.clone())
}

/// The names in the strip, with a mark at the step that is selected and at those that are skipped.
fn steps(state: &State) -> Vec<String> {
    let Some(strip) = state.strip() else {
        return Vec::new();
    };
    let steps = strip.steps.iter().enumerate();
    let steps = steps.map(|(at, step)| {
        let place = at.checked_sub(1).map_or(Step::SensorStage, Step::Edit);
        let selected = if place == strip.selected { ">" } else { "" };
        let skipped = if step.is_skipped { " (skipped)" } else { "" };
        format!("{selected}{}{skipped}", step.name)
    });
    steps.collect()
}

/// The middle of this step in the strip, where 0 is the sensor stage and nothing is scrolled.
fn middle(step: usize) -> f32 {
    step as f32 * 144.0 + 76.0
}

/// Presses this step.
fn press(state: &mut State, step: usize) {
    state.handle(Event::StripPressed(middle(step)));
    state.handle(Event::StripReleased(Some(middle(step))));
}

/// Drags this step to this place.
fn drag(state: &mut State, step: usize, to: f32) {
    state.handle(Event::StripPressed(middle(step)));
    state.handle(Event::StripHeld(to, 0.0));
    state.handle(Event::StripReleased(Some(to)));
}

/// Ends every save that is due or running, and gives how many were started.
fn save_all(state: &mut State, id: PhotoId) -> usize {
    let mut saves = 0;
    while due(state)
        .iter()
        .any(|action| matches!(action, Action::Save(..)))
    {
        saves += 1;
        state.handle(Event::Saved(id, Ok(None)));
    }
    saves
}

/// The state that is saved now, if any is.
fn saved(state: &mut State) -> Option<PhotoState> {
    due(state).into_iter().find_map(|action| match action {
        Action::Save(_, save) => Some(save.state),
        _ => None,
    })
}

/// Lets the exposure go at this number of steps.
fn adjust(state: &mut State, steps: f32) {
    state.handle(Event::ExposureMoved(steps));
    state.handle(Event::AdjustmentFinished);
}

#[test]
fn test_undoing_everything_goes_back_to_the_start_and_redoing_to_the_end()
-> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let mut chains = vec![edits(&state)];
    let mut selected = Vec::new();
    let changes: [fn(&mut State); 9] = [
        |state| adjust(state, 2.0),
        |state| {
            state.handle(Event::EditAdded(NewEdit::Sharpening));
        },
        |state| drag(state, 3, 0.0),
        |state| {
            state.handle(Event::EditEnabled(false));
        },
        |state| {
            state.handle(Event::EditAdded(NewEdit::Exposure));
        },
        |state| {
            state.handle(Event::ExposureTyped("0.25".to_owned()));
            state.handle(Event::ExposureEntered);
        },
        |state| {
            press(state, 1);
            state.handle(Event::EditEnabled(true));
        },
        |state| {
            press(state, 3);
            state.handle(Event::EditRemoved);
        },
        |state| drag(state, 1, 5000.0),
    ];
    for change in changes {
        change(&mut state);
        assert_eq!(save_all(&mut state, id), 1);
        assert_ne!(chains.last(), Some(&edits(&state)));
        chains.push(edits(&state));
        selected.push(state.strip().ok_or("no strip")?.selected);
    }
    for chain in chains.iter().rev().skip(1) {
        state.handle(Event::Undo);
        assert_eq!(saved(&mut state).ok_or("not saved")?.chain.edits, *chain);
        state.handle(Event::Saved(id, Ok(None)));
        assert_eq!(edits(&state), *chain);
    }
    // There is nothing more to undo, and so nothing to save.
    assert!(state.editing().is_some_and(|editing| !editing.can_undo()));
    state.handle(Event::Undo);
    assert_eq!(edits(&state), chains[0]);
    assert_eq!(save_all(&mut state, id), 0);
    for (chain, selected) in chains.iter().skip(1).zip(selected) {
        state.handle(Event::Redo);
        assert_eq!(save_all(&mut state, id), 1);
        assert_eq!(edits(&state), *chain);
        assert_eq!(state.strip().ok_or("no strip")?.selected, selected);
    }
    assert!(state.editing().is_some_and(|editing| !editing.can_redo()));
    state.handle(Event::Redo);
    assert_eq!(save_all(&mut state, id), 0);
    Ok(())
}

#[test]
fn test_undo_selects_the_step_that_it_changes() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    adjust(&mut state, 1.0);
    press(&mut state, 0);
    state.handle(Event::Undo);
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure", "Tone curve"]);
    drag(&mut state, 1, 5000.0);
    assert_eq!(steps(&state), ["Sensor stage", "Tone curve", ">Exposure"]);
    press(&mut state, 0);
    state.handle(Event::Undo);
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure", "Tone curve"]);
    state.handle(Event::EditRemoved);
    assert_eq!(steps(&state), ["Sensor stage", ">Tone curve"]);
    state.handle(Event::EditRemoved);
    assert_eq!(steps(&state), [">Sensor stage"]);
    state.handle(Event::Undo);
    state.handle(Event::Undo);
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure", "Tone curve"]);
    // An edit that is gone once adding it is undone gives way to what was selected before.
    press(&mut state, 0);
    state.handle(Event::EditAdded(NewEdit::Sharpening));
    state.handle(Event::Undo);
    assert_eq!(steps(&state), [">Sensor stage", "Exposure", "Tone curve"]);
    Ok(())
}

#[test]
fn test_change_after_undo_ends_what_could_be_redone() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    adjust(&mut state, 1.0);
    adjust(&mut state, 2.0);
    state.handle(Event::Undo);
    adjust(&mut state, 5.0);
    let chain = edits(&state);
    state.handle(Event::Redo);
    assert_eq!(edits(&state), chain);
    state.handle(Event::Undo);
    state.handle(Event::Undo);
    assert_eq!(edits(&state), PhotoState::starting(0.72).chain.edits);
    Ok(())
}

#[test]
fn test_looking_and_saving_are_not_undone_and_keep_what_can_be() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let look = |state: &mut State| {
        press(state, 0);
        press(state, 2);
        for event in [
            Event::Room(4.0, 4.0),
            Event::Scale(2.0),
            Event::StripScrolled(0.0),
            Event::Save,
            Event::MenuToggled(Menu::Edit),
            Event::Escaped,
        ] {
            state.handle(event);
        }
    };
    look(&mut state);
    assert!(state.editing().is_some_and(|editing| !editing.can_undo()));
    assert_eq!(save_all(&mut state, id), 0);
    state.handle(Event::EditRemoved);
    state.handle(Event::Undo);
    save_all(&mut state, id);
    look(&mut state);
    // Neither side is lost, also when the project goes on in another file.
    state.handle(Event::PlaceChosen(id, Some("b.cahun".into())));
    due(&mut state);
    let project: Arc<dyn Project> = Arc::new(NoProject("b.cahun"));
    state.handle(Event::Saved(id, Ok(Some(project))));
    state.handle(Event::Redo);
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure"]);
    state.handle(Event::Undo);
    assert_eq!(edits(&state), PhotoState::starting(0.72).chain.edits);
    Ok(())
}

#[test]
fn test_sensor_stage_cannot_be_moved_removed_or_skipped() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    drag(&mut state, 0, 5000.0);
    assert_eq!(steps(&state), [">Sensor stage", "Exposure", "Tone curve"]);
    state.handle(Event::EditRemoved);
    state.handle(Event::EditEnabled(false));
    // Nor does an edit get before it.
    drag(&mut state, 1, -5000.0);
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure", "Tone curve"]);
    assert_eq!(save_all(&mut state, id), 0);
    assert!(state.editing().is_some_and(|editing| !editing.can_undo()));
    Ok(())
}

#[test]
fn test_edit_dropped_in_its_own_place_changes_nothing() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    for to in [middle(1) + 3.0, middle(1) + 60.0, middle(0) + 1.0] {
        drag(&mut state, 1, to);
        // Away, and then back again.
        state.handle(Event::StripPressed(middle(2)));
        state.handle(Event::StripHeld(0.0, 0.0));
        state.handle(Event::StripReleased(Some(middle(2))));
        // Given up on the way.
        state.handle(Event::StripPressed(middle(2)));
        state.handle(Event::StripHeld(0.0, 0.0));
        state.handle(Event::Escaped);
        state.handle(Event::StripHeld(1.0, 0.0));
        state.handle(Event::StripReleased(Some(1.0)));
    }
    assert!(due(&mut state).is_empty());
    assert_eq!(save_all(&mut state, id), 0);
    assert!(state.editing().is_some_and(|editing| !editing.can_undo()));
    assert_eq!(edits(&state), PhotoState::starting(0.72).chain.edits);
    Ok(())
}

#[test]
fn test_edit_let_go_outside_the_window_lands_where_it_was_last() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::StripPressed(middle(2)));
    state.handle(Event::StripHeld(0.0, 0.0));
    let strip = state.strip().ok_or("no strip")?;
    assert_eq!(strip.dragged, Some((1, 0)));
    state.handle(Event::StripReleased(None));
    assert_eq!(steps(&state), ["Sensor stage", ">Tone curve", "Exposure"]);
    assert!(state.strip().is_some_and(|strip| strip.dragged.is_none()));
    Ok(())
}

#[test]
fn test_undo_while_a_control_moves_takes_the_movement_back() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    adjust(&mut state, 1.0);
    let chain = edits(&state);
    state.handle(Event::ExposureMoved(2.0));
    state.handle(Event::ExposureMoved(4.0));
    let moved = edits(&state);
    state.handle(Event::Undo);
    assert_eq!(edits(&state), chain);
    // The control is let go only now.
    state.handle(Event::AdjustmentFinished);
    assert_eq!(saved(&mut state).ok_or("not saved")?.chain.edits, chain);
    state.handle(Event::Saved(id, Ok(None)));
    state.handle(Event::Redo);
    assert_eq!(edits(&state), moved);
    // A movement that ends where it began is none.
    state.handle(Event::ExposureMoved(1.0));
    adjust(&mut state, 4.0);
    state.handle(Event::Undo);
    assert_eq!(edits(&state), chain);
    Ok(())
}

#[test]
fn test_undo_drops_a_number_that_was_not_entered_first() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    adjust(&mut state, 3.0);
    let chain = edits(&state);
    for text in ["2", "x", ""] {
        state.handle(Event::ExposureTyped(text.to_owned()));
        state.handle(Event::Undo);
        assert_eq!(edits(&state), chain);
        assert_eq!(
            state.editing().map(Editing::exposure_text).as_deref(),
            Some("1")
        );
    }
    // In the field, that is all it ever does.
    state.handle(Event::ExposureTyped("2".to_owned()));
    state.handle(Event::UndoTyping);
    state.handle(Event::UndoTyping);
    assert_eq!(edits(&state), chain);
    // What was typed is what the field showed anyway.
    state.handle(Event::ExposureTyped("1".to_owned()));
    state.handle(Event::Undo);
    assert_eq!(edits(&state), PhotoState::starting(0.72).chain.edits);
    Ok(())
}

#[test]
fn test_number_that_was_not_entered_counts_when_another_step_is_selected()
-> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::EditAdded(NewEdit::Exposure));
    state.handle(Event::ExposureTyped("2".to_owned()));
    press(&mut state, 1);
    // It went to the edit that it was typed for.
    assert_eq!(state.editing().and_then(Editing::exposure), Some(0.0));
    state.handle(Event::Undo);
    assert_eq!(state.strip().ok_or("no strip")?.selected, Step::Edit(2));
    assert_eq!(state.editing().and_then(Editing::exposure), Some(0.0));
    state.handle(Event::Redo);
    assert_eq!(state.editing().and_then(Editing::exposure), Some(2.0));
    // One that is not allowed is dropped.
    state.handle(Event::ExposureTyped("9".to_owned()));
    press(&mut state, 1);
    assert_eq!(
        state.editing().map(Editing::exposure_text).as_deref(),
        Some("0")
    );
    Ok(())
}

#[test]
fn test_undo_during_and_after_saves_is_saved() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    adjust(&mut state, 1.0);
    let changed = saved(&mut state).ok_or("not saved")?;
    state.handle(Event::Undo);
    assert!(saved(&mut state).is_none());
    // Quitting right after it waits for both saves.
    assert!(state.handle(Event::QuitAsked).is_none());
    assert!(state.handle(Event::Saved(id, Ok(None))).is_none());
    let undone = saved(&mut state).ok_or("the undo was not saved")?;
    assert_ne!(undone, changed);
    assert_eq!(undone, PhotoState::starting(0.72));
    let answer = state.handle(Event::Saved(id, Ok(None)));
    assert!(matches!(answer, Some(Action::AnswerQuit(true))));

    // After a failed save, undo tries again like any change.
    let (mut state, id) = with_project()?;
    adjust(&mut state, 1.0);
    due(&mut state);
    let failed = || Err(SaveError::Failed("there is no room".to_owned()));
    state.handle(Event::Saved(id, failed()));
    assert!(saved(&mut state).is_none() && state.save_warning().is_some());
    state.handle(Event::Undo);
    assert_eq!(saved(&mut state), Some(PhotoState::starting(0.72)));
    state.handle(Event::Saved(id, failed()));
    // The question what to do about it comes before any further change.
    state.handle(Event::Close);
    assert!(state.question().is_some());
    for event in [
        Event::Redo,
        Event::EditRemoved,
        Event::EditAdded(NewEdit::Exposure),
    ] {
        state.handle(event);
        assert!(saved(&mut state).is_none());
    }
    state.handle(Event::QuestionCancelled);
    state.handle(Event::Redo);
    assert_eq!(saved(&mut state), Some(changed));
    Ok(())
}

#[test]
fn test_raw_file_without_a_project_lets_steps_be_selected_only() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    assert_eq!(steps(&state), ["Sensor stage", ">Exposure", "Tone curve"]);
    drag(&mut state, 2, 0.0);
    for event in [
        Event::EditRemoved,
        Event::EditEnabled(false),
        Event::EditAdded(NewEdit::Exposure),
        Event::Undo,
        Event::Redo,
    ] {
        state.handle(event);
    }
    assert!(due(&mut state).is_empty());
    assert_eq!(steps(&state), ["Sensor stage", "Exposure", ">Tone curve"]);
    let strip = state.strip().ok_or("no strip")?;
    assert!(!strip.may_change && state.opening_panel().is_some());
    // The project starts with the same step selected.
    state.handle(Event::StartProject);
    state.handle(Event::Started(id, Ok(Arc::new(NoProject("a.cahun")))));
    assert_eq!(steps(&state), ["Sensor stage", "Exposure", ">Tone curve"]);
    assert!(state.strip().is_some_and(|strip| strip.may_change));
    Ok(())
}

#[test]
fn test_empty_chain_and_a_full_one_both_work() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_state(PhotoState::default())?;
    assert_eq!(steps(&state), [">Sensor stage"]);
    state.handle(Event::EditRemoved);
    state.handle(Event::Undo);
    state.handle(Event::EditAdded(NewEdit::ToneCurve));
    assert_eq!(steps(&state), ["Sensor stage", ">Tone curve"]);

    let edits = vec![NewEdit::Exposure.edit(); EditChain::MAX_EDITS - 1];
    let chain = EditChain { edits };
    let (mut state, _) = with_state(PhotoState {
        chain,
        ..PhotoState::default()
    })?;
    assert!(state.strip().is_some_and(|strip| strip.has_room));
    for _ in 0..2 {
        // The second finds no room, since no project can hold more.
        state.handle(Event::EditAdded(NewEdit::Sharpening));
        let strip = state.strip().ok_or("no strip")?;
        assert_eq!(strip.steps.len(), 1 + EditChain::MAX_EDITS);
        assert!(!strip.has_room);
    }
    state.handle(Event::Undo);
    assert!(state.strip().is_some_and(|strip| strip.has_room));
    Ok(())
}

#[test]
fn test_strip_shows_the_picture_after_each_step() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    let pictures = |state: &State| -> Result<Vec<Arc<Picture>>, &str> {
        let steps = state.strip().ok_or("no strip")?.steps;
        let pictures = steps.into_iter().map(|step| step.picture);
        pictures
            .collect::<Option<_>>()
            .ok_or("a picture is missing")
    };
    let before = pictures(&state)?;
    assert_eq!(before.len(), 3);
    // Only an exact preview changes them.
    state.handle(Event::ExposureMoved(9.0));
    for action in due(&mut state) {
        if let Action::MakeQuick(id, ticket, work) = action {
            let done = work.run(&Workers::all())?;
            state.handle(Event::QuickMade(id, ticket, Some(done), Instant::now()));
        }
    }
    assert_eq!(pictures(&state)?, before);
    state.handle(Event::AdjustmentFinished);
    let redraw = |state: &mut State| -> Result<(), Box<dyn StdError>> {
        let actions = due(state);
        let Some(Action::MakeExact(id, ticket, work, _)) = actions.into_iter().last() else {
            return Err("no exact preview".into());
        };
        state.handle(Event::ExactMade(id, ticket, finished(work, 12, 8)));
        Ok(())
    };
    redraw(&mut state)?;
    let after = pictures(&state)?;
    assert_eq!(after[0], before[0]);
    assert!(after[1] != before[1] && after[2] != before[2]);
    // A skipped edit shows what it is given, and a new one what came last until its own is there.
    state.handle(Event::EditEnabled(false));
    redraw(&mut state)?;
    let skipped = pictures(&state)?;
    assert!(Arc::ptr_eq(&skipped[0], &skipped[1]));
    assert_eq!(
        steps(&state),
        ["Sensor stage", ">Exposure (skipped)", "Tone curve"]
    );
    state.handle(Event::EditAdded(NewEdit::Sharpening));
    let added = pictures(&state)?;
    assert!(Arc::ptr_eq(&added[2], &added[3]));
    Ok(())
}

#[test]
fn test_strip_scrolls_to_what_changes_and_while_dragging() -> Result<(), Box<dyn StdError>> {
    let chain = EditChain {
        edits: vec![NewEdit::Exposure.edit(); 20],
    };
    let (mut state, _) = with_state(PhotoState {
        chain,
        ..PhotoState::default()
    })?;
    let scrolled = |state: &mut State| {
        due(state).into_iter().find_map(|action| match action {
            Action::ScrollStrip(place) => Some(place),
            _ => None,
        })
    };
    state.handle(Event::EditAdded(NewEdit::Sharpening));
    let end = 8.0 + 22.0 * 144.0 + 130.0 + 8.0 - 1000.0;
    assert_eq!(scrolled(&mut state), Some(end));
    state.handle(Event::StripScrolled(end));
    // The last edit is dragged to the left end and held there.
    let last = middle(21) - end;
    state.handle(Event::StripPressed(last));
    assert!(state.strip().is_some_and(|strip| !strip.is_pulled));
    state.handle(Event::StripHeld(0.0, 0.0));
    assert!(state.strip().is_some_and(|strip| strip.is_pulled));
    assert_eq!(scrolled(&mut state), None);
    state.handle(Event::StripHeld(0.0, 0.5));
    assert_eq!(scrolled(&mut state), Some(end - 600.0));
    for _ in 0..10 {
        state.handle(Event::StripHeld(0.0, 0.5));
    }
    assert_eq!(scrolled(&mut state), Some(0.0));
    assert!(state.strip().is_some_and(|strip| !strip.is_pulled));
    state.handle(Event::StripReleased(Some(0.0)));
    assert_eq!(steps(&state)[1], ">Sharpening");
    assert_eq!(scrolled(&mut state), None);
    Ok(())
}
