//! Edits that wait for the user: their marks in the strip, the button that goes from one to the next, and how they come from a
//! preset.

use editor_core::compose::{Compose, Placed, Ratio};
use editor_core::edit::{Edit, EditKind};
use editor_core::frame::Framing;

use super::compose::{
    apply_edits, compose, edits, exposure_of, framed, photo_of, select, turned, with_edits,
};
use super::composing::{INSIDE, Tested, can_undo, drag, edit_at, view, with, with_all};
use super::presets::{file, open_raw, start_with};
use super::wipe::{finished_with, work_off};
use super::*;
use crate::files::CheckedPreset;
use crate::kinds::NewEdit;
use crate::strip::{GAP, NEXT_WIDTH, STEP_WIDTH};

/// The places in the chain of the edits that the strip marks.
fn marked(state: &State) -> Vec<usize> {
    let steps = state.strip().map(|strip| strip.steps).unwrap_or_default();
    let edits = steps.iter().skip(1).enumerate();
    edits
        .filter_map(|(at, step)| step.needs_input.then_some(at))
        .collect()
}

/// Presses the button, and gives the step that is selected then.
fn next(state: &mut State) -> Result<Step, &'static str> {
    state.handle(Event::NextWaitingAsked);
    Ok(state.strip().ok_or("no strip")?.selected)
}

fn skipped(edit: Edit) -> Edit {
    Edit {
        enabled: false,
        ..edit
    }
}

/// Where the strip is scrolled to now, if it is.
fn scrolled(state: &mut State) -> Option<f32> {
    due(state).into_iter().find_map(|action| match action {
        Action::ScrollStrip(place) => Some(place),
        _ => None,
    })
}

#[test]
fn test_mark_goes_when_the_frame_is_placed_and_comes_back_with_undo() -> Tested {
    type Place = fn(&mut State);
    let ways: [Place; 4] = [
        |state| {
            state.handle(Event::FrameUsed);
        },
        |state| drag(state, INSIDE, [3.0, 0.0]),
        |state| {
            state.handle(Event::RatioChosen(Ratio::Free));
        },
        |state| {
            state.handle(Event::NumberMoved(Number::Angle, 30.0));
            state.handle(Event::AdjustmentFinished);
        },
    ];
    for (number, place) in ways.into_iter().enumerate() {
        let mut state = with(compose("1:1")?, 1)?;
        assert_eq!(marked(&state), [1]);
        // Looking at it is not enough.
        select(&mut state, 2)?;
        assert_eq!(marked(&state), [1]);
        place(&mut state);
        assert!(marked(&state).is_empty(), "{number}");
        state.handle(Event::Undo);
        assert_eq!(marked(&state), [1], "{number}");
        state.handle(Event::Redo);
        assert!(marked(&state).is_empty(), "{number}");
    }
    Ok(())
}

#[test]
fn test_only_enabled_edits_that_wait_are_marked() -> Tested {
    let as_shot = Edit::new(EditKind::Compose(Compose::default()));
    let placed = turned(0.0, [36.0, 24.0], [30.0, 20.0])?;
    let chain = vec![as_shot, compose("1:1")?, skipped(compose("5:4")?), placed];
    let mut state = with_all(chain, 3)?;
    assert_eq!(marked(&state), [1]);
    state.handle(Event::EditEnabled(true));
    assert_eq!(marked(&state), [1, 2]);
    state.handle(Event::EditEnabled(false));
    select(&mut state, 2)?;
    state.handle(Event::EditEnabled(false));
    assert!(marked(&state).is_empty());
    // One that the user adds is as shot.
    state.handle(Event::EditAdded(NewEdit::Compose));
    assert!(marked(&state).is_empty());
    Ok(())
}

#[test]
fn test_button_visits_every_waiting_edit_in_order() -> Tested {
    let chain = vec![
        exposure_of(0.5)?,
        compose("1:1")?,
        skipped(compose("5:4")?),
        compose("16:9")?,
        exposure_of(0.25)?,
        compose("4:3")?,
    ];
    let before = chain.clone();
    let mut state = with_all(chain, 0)?;
    for expected in [1, 3, 5, 1] {
        assert_eq!(next(&mut state)?, Step::Edit(expected));
        // It places nothing, and there is nothing to save or undo.
        assert!(!work_off(&mut state)?.contains(&"save"));
        assert!(view(&state)?.is_proposal);
    }
    // From a step that does not wait, skipped ones too.
    for (step, expected) in [(0, 1), (1, 1), (3, 3), (5, 5)] {
        select(&mut state, step)?;
        assert_eq!(next(&mut state)?, Step::Edit(expected), "{step}");
    }
    assert!(!can_undo(&state));
    assert_eq!(edits(&state)?, before);
    for (place, after) in [(5, 1), (1, 3), (3, 3)] {
        state.handle(Event::FrameUsed);
        assert!(!marked(&state).contains(&place));
        assert_eq!(next(&mut state)?, Step::Edit(after));
    }
    // None is left.
    assert!(marked(&state).is_empty());
    select(&mut state, 0)?;
    assert_eq!(next(&mut state)?, Step::SensorStage);
    Ok(())
}

#[test]
fn test_button_finishes_what_was_done_to_the_last_step() -> Tested {
    let start = || with_all(vec![exposure_of(0.5)?, compose("1:1")?, compose("4:3")?], 1);
    let stops = |state: &State| Ok::<_, &'static str>(edits(state)?[0].clone());
    // A control that still moves, and a number that was typed.
    for event in [
        Event::NumberMoved(Number::Exposure, 6.0),
        Event::NumberTyped(Number::Exposure, "2".to_owned()),
    ] {
        let mut state = start()?;
        state.handle(event);
        assert_eq!(next(&mut state)?, Step::Edit(1));
        assert_eq!(stops(&state)?, exposure_of(2.0)?);
        assert!(can_undo(&state));
    }
    // One that is not allowed is dropped.
    let mut state = start()?;
    state.handle(Event::NumberTyped(Number::Exposure, "99".to_owned()));
    next(&mut state)?;
    assert_eq!(stops(&state)?, exposure_of(0.5)?);
    assert!(!can_undo(&state));
    // A frame that is being dragged stays where it is, and the protractor is put away.
    work_off(&mut state)?;
    state.handle(Event::FramePressed(INSIDE, [30.0, 20.0]));
    state.handle(Event::FrameDragged([33.0, 20.0]));
    assert_eq!(next(&mut state)?, Step::Edit(2));
    let placed = edit_at(&state, 1)?.placed();
    assert_eq!(placed, Some(Placed::new([39.0, 24.0], [48.0, 48.0])?));
    state.handle(Event::FrameDragged([40.0, 20.0]));
    assert_eq!(edit_at(&state, 1)?.placed(), placed);
    state.handle(Event::Undo);
    state.handle(Event::StraighteningToggled);
    assert!(state.editing().is_some_and(Editing::is_straightening));
    next(&mut state)?;
    assert!(state.editing().is_some_and(|e| !e.is_straightening()));
    Ok(())
}

#[test]
fn test_button_scrolls_to_the_edit_in_the_room_that_it_leaves() -> Tested {
    const WIDTH: f32 = 640.0;
    let middle = |edit: usize| (edit as f32 + 1.0) * (STEP_WIDTH + GAP) + GAP + STEP_WIDTH / 2.0;
    let mut chain = vec![exposure_of(0.5)?; 12];
    for at in [1, 7] {
        chain[at] = compose("1:1")?;
    }
    let mut state = with_all(chain, 0)?;
    state.handle(Event::StripRoom(WIDTH));
    next(&mut state)?;
    assert_eq!(scrolled(&mut state), None);
    next(&mut state)?;
    let place = scrolled(&mut state).ok_or("not scrolled")?;
    let (left, right) = (middle(7) - STEP_WIDTH / 2.0, middle(7) + STEP_WIDTH / 2.0);
    assert!(left >= place && right <= place + WIDTH - NEXT_WIDTH);
    next(&mut state)?;
    assert!(scrolled(&mut state).is_some_and(|place| place < middle(1)));
    // Also to the only one left, if the user has scrolled away from it.
    state.handle(Event::FrameUsed);
    next(&mut state)?;
    due(&mut state);
    state.handle(Event::StripScrolled(0.0));
    assert_eq!(next(&mut state)?, Step::Edit(7));
    assert_eq!(scrolled(&mut state), Some(place));
    // At the right end, the pointer finds the steps with the button and without it.
    let length = middle(12) - STEP_WIDTH / 2.0 + 130.0 + GAP;
    for room in [WIDTH - NEXT_WIDTH, WIDTH] {
        state.handle(Event::StripScrolled(length - room));
        let visible = middle(11) - (length - room);
        state.handle(Event::StripPressed(visible));
        state.handle(Event::StripReleased(None));
        assert_eq!(state.strip().ok_or("no strip")?.selected, Step::Edit(11));
        next(&mut state)?;
        state.handle(Event::FrameUsed);
    }
    Ok(())
}

#[test]
fn test_raw_file_with_a_preset_shows_what_waits_too() -> Tested {
    let mut state = State::new();
    state.handle(Event::StripRoom(1000.0));
    let id = open_raw(&mut state, None)?;
    let mut preset = PhotoState::default();
    preset.chain.edits = vec![exposure_of(0.5)?, compose("1:1")?];
    let preset = CheckedPreset {
        file: file("one"),
        state: preset,
        mistakes: Vec::new(),
    };
    start_with(&mut state, id, "one", Ok(preset));
    assert_eq!(marked(&state), [1]);
    assert_eq!(next(&mut state)?, Step::Edit(1));
    assert_eq!(marked(&state), [1]);
    Ok(())
}

#[test]
fn test_preset_waits_in_a_project_with_the_pixels_of_the_command_line() -> Tested {
    let sensor = photo_of(72, 48, (1, 1))?;
    let placed = turned(5.0, [30.0, 24.0], [20.0, 20.0])?;
    let own = vec![exposure_of(0.5)?, placed.clone()];
    let mut state = with_edits(sensor, own.clone())?;
    state.handle(Event::Room(72.0, 48.0));
    work_off(&mut state)?;
    // Without a compose edit in the preset, the photo keeps its angle and frame.
    let brighter = exposure_of(1.0)?;
    apply_edits(&mut state, vec![brighter.clone()])?;
    assert_eq!(edits(&state)?, [brighter.clone(), placed]);
    assert_eq!(framed(&state)?.0, (20, 20));
    state.handle(Event::Undo);
    assert_eq!(edits(&state)?, own);
    // With one, it waits, and the photo has its frame as shot.
    apply_edits(&mut state, vec![brighter.clone(), compose("2:3")?])?;
    assert_eq!(marked(&state), [1]);
    assert_eq!(edits(&state)?, [brighter.clone(), compose("3:2")?]);
    let as_shot = Framing::of(&state.photo.as_ref().ok_or("no photo")?.sensor).as_shot();
    assert_eq!(framed(&state)?, ((48, 48), as_shot));
    // `cahun develop` applies the same chain in the same way.
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    let newest = &photo.pictures.last().ok_or("no picture")?.right;
    assert_eq!(**newest, finished_with(&state, &edits(&state)?)?);
    let without = [brighter, Edit::new(EditKind::Compose(Compose::default()))];
    assert_eq!(**newest, finished_with(&state, &without)?);
    state.handle(Event::Undo);
    assert_eq!(edits(&state)?, own);
    assert!(marked(&state).is_empty());
    Ok(())
}
