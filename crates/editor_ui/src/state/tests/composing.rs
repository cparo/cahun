//! A compose edit in use: its frame, its controls, and how large the photo is shown meanwhile.

use editor_core::compose::{Compose, Placed, Ratio};
use editor_core::edit::{Edit, EditKind};
use editor_core::frame::Framing;
use editor_core::image::Image;
use editor_core::part::Part;
use editor_core::placing::End;
use editor_core::sharpening::Sharpening;

use super::compose::{
    apply_edits, check_shown, compose, edits, exposure_of, framed, photo_of, select, turned,
    with_edits, with_state,
};
use super::wipe::{finished_with, work_off};
use super::*;
use crate::compose_view::ComposeView;
use crate::strip::Share;

pub(super) type Tested = Result<(), Box<dyn StdError>>;

/// The size of the photo in most of these tests.
const PHOTO: Size = (72, 48);

pub(super) const INSIDE: Grip = Grip {
    across: None,
    down: None,
};

pub(super) const CORNER: Grip = Grip {
    across: Some(End::End),
    down: Some(End::End),
};

/// A window with a project of a photo of 72 x 48 pixels, in an area of the same size. It has exposure, this edit and sharpening, and
/// the edit with this number is selected.
pub(super) fn with(edit: Edit, selected: usize) -> Result<State, Box<dyn StdError>> {
    let sharpening = Edit::new(EditKind::Sharpening(Sharpening::default()));
    let chain = vec![exposure_of(0.5)?, edit, sharpening];
    with_all(chain, selected)
}

pub(super) fn with_all(chain: Vec<Edit>, selected: usize) -> Result<State, Box<dyn StdError>> {
    let mut state = with_edits(photo_of(72, 48, (3, 2))?, chain)?;
    state.handle(Event::Room(72.0, 48.0));
    select(&mut state, selected)?;
    Ok(state)
}

/// The compose edit with this place in the chain.
pub(super) fn edit_at(state: &State, at: usize) -> Result<Compose, Box<dyn StdError>> {
    match edits(state)?.get(at).map(|edit| &edit.kind) {
        Some(EditKind::Compose(compose)) => Ok(*compose),
        other => Err(format!("{other:?}").into()),
    }
}

pub(super) fn shown_photo(state: &State) -> Result<ShownPhoto, &'static str> {
    match state.content() {
        Content::Photo(photo) => Ok(photo),
        _ => Err("no photo"),
    }
}

pub(super) fn view(state: &State) -> Result<ComposeView, &'static str> {
    let compose = shown_photo(state)?.compose;
    compose.map(|view| *view).ok_or("no compose edit in use")
}

pub(super) fn part(left: usize, top: usize, width: usize, height: usize) -> Part {
    Part {
        left,
        top,
        width,
        height,
    }
}

/// Drags this part of the frame so far, in two movements.
pub(super) fn drag(state: &mut State, grip: Grip, [right, down]: [f64; 2]) {
    state.handle(Event::FramePressed(grip, [30.0, 20.0]));
    let half = [30.0 + right / 2.0, 20.0 + down / 2.0];
    state.handle(Event::FrameDragged(half));
    state.handle(Event::FrameReleased(Some([30.0 + right, 20.0 + down])));
}

pub(super) fn can_undo(state: &State) -> bool {
    state.editing().is_some_and(Editing::can_undo)
}

#[test]
fn test_moving_the_frame_makes_no_image_again_and_is_one_change() -> Tested {
    let mut state = with(turned(0.0, [36.0, 24.0], [30.0, 20.0])?, 2)?;
    assert_eq!(framed(&state)?, (PHOTO, Part::whole((72, 48))));
    assert_eq!(view(&state)?.frame, Some(part(21, 14, 30, 20)));
    let before = shown_photo(&state)?.pictures;
    state.handle(Event::FramePressed(INSIDE, [30.0, 20.0]));
    for (at, expected) in [
        ([33.0, 20.0], part(24, 14, 30, 20)),
        ([1000.0, 21.0], part(42, 15, 30, 20)),
        ([25.0, 18.0], part(16, 12, 30, 20)),
    ] {
        state.handle(Event::FrameDragged(at));
        assert!(work_off(&mut state)?.is_empty());
        assert_eq!(view(&state)?.frame, Some(expected));
        let now = shown_photo(&state)?.pictures;
        assert!(Arc::ptr_eq(&now[0].right, &before[0].right));
        // The strip follows.
        let strip = state.strip().ok_or("no strip")?;
        let share = |at: usize, side: f32| at as f32 / side;
        let expected: Share = [
            share(expected.left, 72.0),
            share(expected.top, 48.0),
            share(30, 72.0),
            share(20, 48.0),
        ];
        let parts: Vec<Share> = strip.steps.iter().map(|step| step.part).collect();
        assert_eq!(parts, [WHOLE, WHOLE, expected, expected]);
        assert!(strip.steps.iter().all(|step| step.picture.is_some()));
    }
    state.handle(Event::FrameReleased(Some([25.0, 18.0])));
    assert_eq!(work_off(&mut state)?, ["save"]);
    assert_eq!(
        edit_at(&state, 1)?.placed(),
        Some(Placed::new([31.0, 22.0], [30.0, 20.0])?)
    );
    state.handle(Event::Undo);
    assert_eq!(view(&state)?.frame, Some(part(21, 14, 30, 20)));
    assert!(!can_undo(&state));
    assert_eq!(work_off(&mut state)?, ["save"]);
    Ok(())
}

#[test]
fn test_a_frame_that_ends_where_it_was_is_no_change() -> Tested {
    for edit in [
        turned(7.0, [36.0, 24.0], [30.0, 20.0])?,
        compose("1:1")?,
        Edit::new(EditKind::Compose(Compose::default())),
    ] {
        let mut state = with(edit, 2)?;
        let before = edits(&state)?;
        state.handle(Event::FramePressed(CORNER, [30.0, 20.0]));
        state.handle(Event::FrameReleased(Some([30.0, 20.0])));
        state.handle(Event::FramePressed(CORNER, [30.0, 20.0]));
        state.handle(Event::FrameDragged([20.0, 10.0]));
        assert_ne!(edits(&state)?, before);
        // A key that is let go in the middle of it ends nothing.
        state.handle(Event::AdjustmentFinished);
        assert!(state.editing().is_some_and(Editing::is_moving));
        state.handle(Event::FrameDragged([30.0, 20.0]));
        state.handle(Event::FrameReleased(None));
        assert_eq!(edits(&state)?, before);
        // Escape gives the frame back too, and the pointer holds it no longer.
        state.handle(Event::FramePressed(CORNER, [30.0, 20.0]));
        state.handle(Event::FrameDragged([20.0, 10.0]));
        state.handle(Event::Escaped);
        state.handle(Event::FrameDragged([10.0, 10.0]));
        state.handle(Event::FrameReleased(Some([10.0, 10.0])));
        assert_eq!(edits(&state)?, before);
        assert!(!can_undo(&state) && work_off(&mut state)?.is_empty());
    }
    Ok(())
}

#[test]
fn test_selecting_and_leaving_a_waiting_edit_changes_nothing() -> Tested {
    let mut state = with(compose("1:1")?, 1)?;
    let before = state.editing().ok_or("no project")?.state().clone();
    // It has no effect yet but the frame as shot.
    assert_eq!(framed(&state)?, (PHOTO, Part::whole((72, 48))));
    for _ in 0..2 {
        select(&mut state, 2)?;
        let view = view(&state)?;
        assert!(view.is_proposal);
        assert_eq!(view.frame, Some(part(12, 0, 48, 48)));
        select(&mut state, 3)?;
        assert!(shown_photo(&state)?.compose.is_none());
    }
    let editing = state.editing().ok_or("no project")?;
    assert!(!editing.can_undo() && !editing.is_unsaved() && !editing.is_busy());
    assert_eq!(*editing.state(), before);
    // Using it is one change.
    select(&mut state, 2)?;
    state.handle(Event::FrameUsed);
    assert_eq!(work_off(&mut state)?, ["save"]);
    let placed = view(&state)?;
    assert!(!placed.is_proposal);
    assert_eq!(placed.frame, Some(part(12, 0, 48, 48)));
    select(&mut state, 3)?;
    assert_eq!(framed(&state)?, ((48, 48), part(12, 0, 48, 48)));
    state.handle(Event::Undo);
    work_off(&mut state)?;
    assert!(view(&state)?.is_proposal);
    // So is changing it.
    for event in [
        Event::NumberMoved(Number::Angle, 30.0),
        Event::RatioChosen(Ratio::Free),
        Event::RatioTyped("7:5".to_owned()),
        Event::QuarterTurned(true),
    ] {
        state.handle(event);
        state.handle(Event::NumberEntered);
        assert!(!view(&state)?.is_proposal);
        state.handle(Event::Undo);
        assert!(view(&state)?.is_proposal && !can_undo(&state));
    }
    Ok(())
}

#[test]
fn test_angle_and_back_gives_the_frame_that_was_placed() -> Tested {
    let edit = turned(0.0, [50.0, 30.0], [40.0, 30.0])?;
    let mut state = with(edit.clone(), 2)?;
    let frame = view(&state)?.frame;
    let enter = |state: &mut State, text: &str| {
        state.handle(Event::NumberTyped(Number::Angle, text.to_owned()));
        state.handle(Event::NumberEntered);
    };
    enter(&mut state, "33.25");
    // What is shown until the new picture is there has its own frame.
    assert_eq!(view(&state)?.frame, frame);
    assert_eq!(work_off(&mut state)?, ["save", "quick", "exact"]);
    let turned = view(&state)?;
    assert!(turned.frame != frame && turned.area[0][1] != turned.area[1][1]);
    // The same after opening the project again.
    let saved = state.editing().ok_or("no project")?.state().clone();
    let mut again = with_state(photo_of(72, 48, (3, 2))?, saved)?;
    again.handle(Event::Room(72.0, 48.0));
    select(&mut again, 2)?;
    assert_eq!(view(&again)?, turned);
    for state in [&mut state, &mut again] {
        enter(state, "0");
        work_off(state)?;
        assert_eq!(view(state)?.frame, frame);
        assert_eq!(edits(state)?[1], edit);
        // One that is not allowed changes nothing.
        enter(state, "180.5");
        assert_eq!(edits(state)?[1], edit);
        assert_eq!(
            state.editing().map(|editing| editing.text(Number::Angle)),
            Some("180.5".to_owned())
        );
    }
    Ok(())
}

#[test]
fn test_moving_the_angle_gives_quick_previews_with_their_own_frame() -> Tested {
    let mut state = with(turned(0.0, [36.0, 24.0], [40.0, 30.0])?, 2)?;
    for place in [20.0, 45.0, 300.0] {
        state.handle(Event::NumberMoved(Number::Angle, place));
        assert_eq!(work_off(&mut state)?, ["quick"], "{place}");
        let frame = view(&state)?.frame.ok_or("no frame")?;
        let (full, _) = framed(&state)?;
        assert!(frame.right() <= full.0 as usize && frame.bottom() <= full.1 as usize);
        assert!(full.0 > 72 && full.1 > 48);
    }
    state.handle(Event::AdjustmentFinished);
    // It kept its size while it turned, and is now fitted into the area again.
    assert_eq!(work_off(&mut state)?, ["save", "quick", "exact"]);
    state.handle(Event::Undo);
    assert!(!can_undo(&state));
    Ok(())
}

#[test]
fn test_photo_cut_to_its_frame_is_the_export_in_the_size_shown() -> Tested {
    for (grip, angle, room) in [
        (INSIDE, 0.0, 20.0),
        (CORNER, -9.0, 20.0),
        (CORNER, 90.0, 99.0),
    ] {
        let mut state = with(turned(angle, [36.0, 24.0], [30.0, 20.0])?, 2)?;
        drag(&mut state, grip, [5.0, 3.0]);
        state.handle(Event::Room(room, room));
        select(&mut state, 1)?;
        let chain = edits(&state)?;
        let photo = shown_photo(&state)?;
        let newest = &photo.pictures.last().ok_or("no picture")?.right;
        // All of this is as an export does it, and only then reduced.
        let whole = finished_with(&state, &chain)?;
        assert_eq!(whole.photo(), photo.full);
        let fitted = editor_core::reduce::fitted_size(
            (photo.full.0 as usize, photo.full.1 as usize),
            (room as usize, room as usize),
        );
        assert_eq!(newest.part(), Part::whole(fitted));
        let developed = state
            .photo
            .as_ref()
            .and_then(|photo| photo.developed.as_ref());
        let finished: &Image<LinearSrgb> = &developed.ok_or("not developed")?.finished;
        let workers = Workers::all();
        assert_eq!(whole, Picture::whole(finished, whole.frame(), &workers)?);
        let size = (fitted.0 as u32, fitted.1 as u32);
        assert_eq!(
            **newest,
            Picture::new(finished, size, whole.frame(), &workers)?
        );
        // While the edit is in use, it is the same inside the frame.
        state.handle(Event::Room(200.0, 200.0));
        select(&mut state, 2)?;
        check_shown(&state, &chain, "in use")?;
    }
    Ok(())
}

/// The level, and what is in the middle of the area.
fn zoom(state: &State) -> Result<Zoom, &'static str> {
    Ok(shown_photo(state)?.zoom)
}

#[test]
fn test_zoom_comes_back_however_the_edit_is_left() -> Tested {
    let mut state = with(turned(0.0, [36.0, 24.0], [60.0, 40.0])?, 1)?;
    state.handle(Event::Room(30.0, 20.0));
    state.handle(Event::ZoomedTo(Level::Full));
    state.handle(Event::PhotoDragged(9.0, 7.0));
    work_off(&mut state)?;
    let before = zoom(&state)?;
    assert_ne!(before, Zoom::default());
    type Leave = fn(&mut State) -> Tested;
    let ways: [Leave; 5] = [
        |state| select(state, 3),
        |state| {
            state.handle(Event::EditRemoved);
            Ok(())
        },
        |state| {
            // Redoing goes back to what was removed, and undoing that to the edit itself.
            state.handle(Event::Undo);
            work_off(state)?;
            assert_eq!(zoom(state)?, Zoom::default());
            state.handle(Event::Redo);
            work_off(state)?;
            assert!(shown_photo(state)?.compose.is_none());
            assert_ne!(zoom(state)?, Zoom::default());
            state.handle(Event::Undo);
            select(state, 1)
        },
        |state| {
            // Changing it and undoing that leave it in use.
            state.handle(Event::RatioSwapped);
            state.handle(Event::Undo);
            work_off(state)?;
            assert_eq!(state.zoom_level(), Some(Level::Double));
            select(state, 0)
        },
        |state| apply_edits(state, vec![exposure_of(1.0)?]),
    ];
    for (number, leave) in ways.into_iter().enumerate() {
        if number != 2 {
            select(&mut state, 2)?;
            assert_eq!(zoom(&state)?, Zoom::default(), "{number}");
            assert_eq!(state.zoom_level(), Some(Level::Fit));
            // Other levels work meanwhile, with scrolling.
            state.handle(Event::ZoomedTo(Level::Double));
            state.handle(Event::PhotoScrolled(-50.0, 3.0));
            work_off(&mut state)?;
            assert_eq!(state.zoom_level(), Some(Level::Double));
            assert!(shown_photo(&state)?.can_move);
        }
        leave(&mut state)?;
        work_off(&mut state)?;
        assert!(shown_photo(&state)?.compose.is_none(), "{number}");
        assert_eq!(zoom(&state)?, before, "{number}");
    }
    // The next photo starts with all of it in view.
    let id = open(&mut state, "b.raf")?;
    let (_, work) = developing(read(&mut state, id, raw_photo()?))?;
    state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
    work_off(&mut state)?;
    assert_eq!(zoom(&state)?, Zoom::default());
    Ok(())
}

#[test]
fn test_ratios_are_chosen_typed_and_swapped() -> Tested {
    let mut state = with(turned(0.0, [36.0, 24.0], [30.0, 20.0])?, 2)?;
    let size = |state: &State| -> Result<(usize, usize), Box<dyn StdError>> {
        Ok(view(state)?.frame.ok_or("no frame")?.size())
    };
    let text = |state: &State| state.editing().map(Editing::ratio_text);
    let first = edit_at(&state, 1)?;
    assert_eq!(text(&state), Some(String::new()));
    state.handle(Event::RatioSwapped);
    assert_eq!(size(&state)?, (20, 30));
    state.handle(Event::RatioSwapped);
    assert_eq!(edit_at(&state, 1)?, first);
    state.handle(Event::RatioTyped(" 6 : 1 ".to_owned()));
    // It counts only once it is entered.
    assert_eq!(size(&state)?, (30, 20));
    state.handle(Event::NumberEntered);
    assert_eq!(size(&state)?, (60, 10));
    assert_eq!(text(&state), Some("6:1".to_owned()));
    for wrong in ["6", "0:1", "1:101", "a:b", "1.5:1"] {
        let before = edits(&state)?;
        state.handle(Event::RatioTyped(wrong.to_owned()));
        state.handle(Event::NumberEntered);
        let editing = state.editing().ok_or("no project")?;
        assert!(editing.ratio_problem().is_some(), "{wrong}");
        assert!(editing.problem_with(Number::Angle).is_none());
        assert_eq!(edits(&state)?, before);
        // Escape gives back what there was.
        state.handle(Event::Escaped);
        assert_eq!(text(&state), Some("6:1".to_owned()));
    }
    // Typing a number takes the ratio as entered.
    state.handle(Event::RatioTyped("1:1".to_owned()));
    state.handle(Event::NumberTyped(Number::Angle, "1".to_owned()));
    assert_eq!(text(&state), Some("1:1".to_owned()));
    state.handle(Event::RatioChosen(Ratio::AsShot));
    assert_eq!(edit_at(&state, 1)?.angle(), 1.0);
    // Two swaps, two ratios typed, the angle and the one chosen.
    for _ in 0..6 {
        assert!(can_undo(&state));
        state.handle(Event::Undo);
    }
    assert!(!can_undo(&state));
    assert_eq!(edit_at(&state, 1)?, first);
    Ok(())
}

#[test]
fn test_quarter_turns_take_the_frame_along() -> Tested {
    let mut state = with(turned(0.0, [20.0, 24.0], [30.0, 20.0])?, 2)?;
    state.handle(Event::QuarterTurned(true));
    assert_eq!(work_off(&mut state)?, ["save", "quick", "exact"]);
    assert_eq!(framed(&state)?.0, (48, 72));
    assert_eq!(view(&state)?.frame, Some(part(14, 5, 20, 30)));
    state.handle(Event::QuarterTurned(false));
    work_off(&mut state)?;
    assert_eq!(view(&state)?.frame, Some(part(5, 14, 30, 20)));
    Ok(())
}

#[test]
fn test_each_of_several_edits_stays_within_the_one_before() -> Tested {
    let chain = vec![
        turned(10.0, [36.0, 24.0], [40.0, 24.0])?,
        exposure_of(0.5)?,
        turned(-25.0, [36.0, 24.0], [20.0, 10.0])?,
    ];
    let sensor = photo_of(72, 48, (3, 2))?;
    let framing = Framing::of(&sensor);
    let mut state = with_all(chain, 1)?;
    // All of it fits in there when it is turned too.
    state.handle(Event::Room(200.0, 200.0));
    for (step, at) in [(1, 0), (3, 2)] {
        select(&mut state, step)?;
        for offset in [[500.0, 2.0], [-500.0, -500.0], [3.0, 500.0]] {
            drag(&mut state, INSIDE, offset);
            drag(&mut state, CORNER, offset);
            work_off(&mut state)?;
            let chain = edits(&state)?;
            let (shown, frame) = (framed(&state)?.0, view(&state)?.frame);
            let frame = frame.ok_or("no frame")?;
            assert!(frame.right() <= shown.0 as usize && frame.bottom() <= shown.1 as usize);
            // What is shown is the photo up to this edit's frame, and later frames are left out.
            let shown = Edit {
                enabled: step == 3,
                ..chain[2].clone()
            };
            check_shown(
                &state,
                &[chain[0].clone(), chain[1].clone(), shown],
                "several",
            )?;
            let frames = editor_core::edit::EditChain { edits: chain }.frames(&framing);
            assert_eq!(frames[at].size(), frame.size());
        }
    }
    // The strip has a picture of each step all the time.
    select(&mut state, 1)?;
    let strip = state.strip().ok_or("no strip")?;
    assert!(strip.steps.iter().all(|step| step.picture.is_some()));
    Ok(())
}

#[test]
fn test_nothing_changes_the_frame_under_the_export_panel() -> Tested {
    let mut state = with(compose("1:1")?, 2)?;
    state.handle(Event::ExportAsked);
    assert!(state.export_panel().is_some());
    let before = edits(&state)?;
    for event in [
        Event::FrameUsed,
        Event::RatioChosen(Ratio::Free),
        Event::RatioSwapped,
        Event::QuarterTurned(true),
    ] {
        state.handle(event);
        assert_eq!(edits(&state)?, before);
    }
    Ok(())
}
