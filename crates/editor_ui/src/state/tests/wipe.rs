//! The wipe in the window: what is on both sides of it, when it is hidden, and what it starts.

use editor_core::color::fit_to_srgb;
use editor_core::develop::develop;
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;
use editor_core::sharpening::Sharpening;

use super::*;
use crate::strip::{GAP, STEP_WIDTH};

/// The size of the tiny photo, which is also that of the area.
const SIZE: Size = (12, 8);

/// A state with exposure, a tone curve, a skipped exposure and sharpening. None of those that are applied leaves the photo
/// as it is.
fn four_edits() -> Result<PhotoState, Box<dyn StdError>> {
    let mut state = PhotoState::starting(0.72);
    let exposure = |stops| Exposure::new(1, stops).map(|edit| Edit::new(EditKind::Exposure(edit)));
    state.chain.edits[0] = exposure(0.5)?;
    let mut skipped = exposure(-1.0)?;
    skipped.enabled = false;
    let sharpening = EditKind::Sharpening(Sharpening::default());
    state.chain.edits.extend([skipped, Edit::new(sharpening)]);
    Ok(state)
}

/// Makes everything that is due until nothing is, and gives what that was.
pub(super) fn work_off(state: &mut State) -> Result<Vec<&'static str>, Box<dyn StdError>> {
    let (mut done, workers) = (Vec::new(), Workers::all());
    loop {
        let actions = due(state);
        if actions.is_empty() {
            return Ok(done);
        }
        for action in actions {
            let (name, event) = match action {
                Action::MakeQuick(id, ticket, work) => {
                    let made = work.run(&workers)?;
                    let event = Event::QuickMade(id, ticket, Some(made), Instant::now());
                    ("quick", event)
                }
                Action::MakeExact(id, ticket, work, _) => {
                    let made = Ok(work.run(&workers)?);
                    ("exact", Event::ExactMade(id, ticket, made))
                }
                Action::Reduce(id, ticket, work, _) => {
                    let made = Some(work.run(&workers)?);
                    ("reduce", Event::Reduced(id, ticket, made))
                }
                Action::MakeLeft(id, ticket, work, _) => {
                    let made = Some(work.run(&workers)?);
                    ("left", Event::LeftMade(id, ticket, made))
                }
                Action::Save(id, _) => ("save", Event::Saved(id, Ok(None))),
                Action::RememberPreset(_) => ("remember", Event::PresetRemembered(Ok(()))),
                Action::ScrollStrip(_) => continue,
                other => return Err(format!("{other:?}").into()),
            };
            done.push(name);
            state.handle(event);
        }
    }
}

/// A window with this photo open and drawn. The first edit is selected.
fn with(path: &str, photo: Opened) -> Result<State, Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(SIZE.0 as f32, SIZE.1 as f32));
    state.handle(Event::StripRoom(2000.0));
    let id = open(&mut state, path)?;
    let (_, work) = developing(read(&mut state, id, photo))?;
    state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
    assert_eq!(work_off(&mut state)?, ["reduce", "left"]);
    Ok(state)
}

fn with_project() -> Result<State, Box<dyn StdError>> {
    with("a.cahun", project_photo("a.cahun", four_edits()?)?)
}

/// Selects the step with this number, where the sensor stage is 0.
fn select(state: &mut State, step: usize) {
    state.handle(Event::StripPressed(
        (STEP_WIDTH + GAP) * (step as f32 + 0.5),
    ));
    state.handle(Event::StripReleased(None));
}

/// Where the line is, and what is on both sides of it. `None` while the wipe is hidden.
pub(super) fn wipe(state: &State) -> Option<(Wipe, Sides<Arc<Picture>>)> {
    let Content::Photo(photo) = state.content() else {
        return None;
    };
    Some((photo.wipe?, photo.pictures.last()?.clone()))
}

/// The photo with these edits only, as an export has it.
pub(super) fn finished_with(state: &State, edits: &[Edit]) -> Result<Picture, Box<dyn StdError>> {
    let sensor = &state.photo.as_ref().ok_or("no photo")?.sensor;
    let workers = Workers::all();
    let stage = state.editing().ok_or("no project")?.state().sensor_stage;
    let developed = develop(sensor, &stage, &workers)?;
    let chain = EditChain {
        edits: edits.to_vec(),
    };
    let frame = chain.frame(&Framing::of(sensor));
    let image = fit_to_srgb(
        chain.apply(developed.image, &workers)?.cut(&workers)?,
        &workers,
    )?;
    Ok(Picture::new(&image, full_size(frame), frame, &workers)?)
}

#[test]
fn test_each_step_shows_the_chain_cut_off_after_it() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    let edits = four_edits()?.chain.edits;
    // The last of these is skipped, and looks as the one before it. Sharpening, the last, has nothing after it.
    for (step, work) in [
        (0, vec!["left"]),
        (1, vec!["left"]),
        (2, vec!["left"]),
        (3, vec![]),
    ] {
        select(&mut state, step);
        assert_eq!(work_off(&mut state)?, work, "{step}");
        let (_, sides) = wipe(&state).ok_or("no wipe")?;
        let left = sides.left.ok_or("no left side")?;
        assert_eq!(*left, finished_with(&state, &edits[..step])?, "{step}");
        assert_eq!(*sides.right, finished_with(&state, &edits)?, "{step}");
    }
    select(&mut state, 4);
    assert!(work_off(&mut state)?.is_empty());
    assert!(wipe(&state).is_none());
    Ok(())
}

#[test]
fn test_both_sides_follow_a_moving_control() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    for (steps, level) in [(1.0, Level::Fit), (2.0, Level::Double)] {
        state.handle(Event::ZoomedTo(level));
        work_off(&mut state)?;
        state.handle(Event::NumberMoved(Number::Exposure, steps));
        assert_eq!(work_off(&mut state)?, ["quick"]);
        let edits = state
            .editing()
            .ok_or("no project")?
            .state()
            .chain
            .edits
            .clone();
        let (_, quick) = wipe(&state).ok_or("no wipe")?;
        let left = quick.left.ok_or("no left side")?;
        // At its own size, a quick preview has the very pixels of the exact one.
        // Each side is there where it is seen, and no further.
        assert_eq!(left.part().right(), quick.right.part().left);
        let expected = [&edits[..1], &edits].map(|edits| finished_with(&state, edits));
        for (found, whole) in [left, quick.right].iter().zip(expected) {
            let (whole, part) = (whole?, found.part());
            let (pixels, _) = whole.bytes().as_chunks::<8>();
            let rows = (part.top..part.bottom()).map(|row| &pixels[row * 12..]);
            let pixels = rows.flat_map(|row| &row[part.left..part.right()]);
            let pixels: Vec<u8> = pixels.flatten().copied().collect();
            assert_eq!(found.bytes(), pixels);
        }
        state.handle(Event::AdjustmentFinished);
        assert_eq!(work_off(&mut state)?, ["save", "exact"]);
        let (_, sides) = wipe(&state).ok_or("no wipe")?;
        let left = sides.left.ok_or("no left side")?;
        assert_eq!(*left, finished_with(&state, &edits[..1])?);
        assert_eq!(*sides.right, finished_with(&state, &edits)?);
    }
    Ok(())
}

#[test]
fn test_wipe_hides_and_comes_back_in_the_same_place() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    assert_eq!(wipe(&state).map(|(wipe, _)| wipe), Some(Wipe::default()));
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    let line = Wipe::default().line(&photo.zoom.place(photo.full, SIZE), SIZE);
    let moved = line.ok_or("no line")?.moved_to(3.0);
    state.handle(Event::WipeMoved(moved));
    let shown = |state: &State| wipe(state).map(|(wipe, _)| wipe);
    assert_eq!(shown(&state), Some(moved));
    // The last step.
    select(&mut state, 4);
    assert!(work_off(&mut state)?.is_empty() && shown(&state).is_none());
    // The one before, until the last is skipped too.
    select(&mut state, 2);
    work_off(&mut state)?;
    assert_eq!(shown(&state), Some(moved));
    select(&mut state, 4);
    state.handle(Event::EditEnabled(false));
    select(&mut state, 2);
    work_off(&mut state)?;
    assert!(shown(&state).is_none());
    select(&mut state, 1);
    work_off(&mut state)?;
    assert_eq!(shown(&state), Some(moved));
    // The picker, which needs nothing to be made again when it is put away.
    select(&mut state, 0);
    work_off(&mut state)?;
    for is_shown in [false, true] {
        state.handle(Event::PickerToggled);
        assert!(work_off(&mut state)?.is_empty());
        assert_eq!(shown(&state), is_shown.then_some(moved));
    }
    // With another level of zoom too.
    state.handle(Event::ZoomedTo(Level::Full));
    work_off(&mut state)?;
    assert_eq!(shown(&state), Some(moved));
    // The next photo starts in the center.
    let id = open(&mut state, "b.raf")?;
    let (_, work) = developing(read(&mut state, id, raw_photo()?))?;
    state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
    work_off(&mut state)?;
    assert_eq!(shown(&state), Some(Wipe::default()));
    Ok(())
}

/// Which labels show, of the left and the right side.
fn labels(state: &State) -> [bool; 2] {
    match state.content() {
        Content::Photo(photo) => photo.label_places.map(|place| place.is_some()),
        _ => [false; 2],
    }
}

#[test]
fn test_labels_show_while_the_line_is_held_and_a_little_longer() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    // The tiny photo has room for them if a logical pixel is a tenth of a physical one. It is then 48 physical ones wide.
    let room = (48, 32);
    state.handle(Event::Scale(0.1));
    state.handle(Event::Room(480.0, 320.0));
    state.handle(Event::ZoomedTo(Level::Quadruple));
    work_off(&mut state)?;
    assert_eq!(labels(&state), [false; 2]);
    state.handle(Event::WipeHeld);
    assert_eq!(labels(&state), [true; 2]);
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    let line = Wipe::default().line(&photo.zoom.place(photo.full, room), room);
    let line = line.ok_or("no line")?;
    for (x, expected) in [
        (8.0, [false, true]),
        (40.0, [true, false]),
        (30.0, [true; 2]),
    ] {
        state.handle(Event::WipeMoved(line.moved_to(x)));
        assert_eq!(labels(&state), expected, "{x}");
    }
    let now = Instant::now();
    state.handle(Event::WipeReleased(now));
    assert_eq!(labels(&state), [true; 2]);
    // Taken again, they do not end.
    state.handle(Event::WipeHeld);
    state.handle(Event::WipeLabelsOver);
    assert_eq!(labels(&state), [true; 2]);
    state.handle(Event::WipeReleased(now));
    // They hide with the line. The picker is among the controls of the sensor stage.
    select(&mut state, 0);
    work_off(&mut state)?;
    assert_eq!(labels(&state), [true; 2]);
    for is_shown in [false, true] {
        state.handle(Event::PickerToggled);
        assert!(work_off(&mut state)?.is_empty());
        assert_eq!(labels(&state), [is_shown; 2]);
    }
    state.handle(Event::WipeLabelsOver);
    assert_eq!(labels(&state), [false; 2]);
    // None of this needs anything to be made or saved.
    assert!(due(&mut state).is_empty());
    assert!(!state.editing().ok_or("no project")?.can_undo());
    Ok(())
}

#[test]
fn test_moving_the_line_and_selecting_change_nothing() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    let before = state.editing().ok_or("no project")?.state().clone();
    let (_, sides) = wipe(&state).ok_or("no wipe")?;
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    let place = photo.zoom.place(photo.full, SIZE);
    let line = Wipe::default().line(&place, SIZE).ok_or("no line")?;
    for x in [0.0, 4.0, 12.0, 7.5] {
        state.handle(Event::WipeMoved(line.moved_to(x)));
        assert!(due(&mut state).is_empty());
        let (_, now) = wipe(&state).ok_or("no wipe")?;
        assert!(Arc::ptr_eq(&now.right, &sides.right));
    }
    for step in [0, 4, 1, 3, 2, 4] {
        select(&mut state, step);
        let work = work_off(&mut state)?;
        // The finished image, its picture and the strip's are not made again.
        assert!(work.iter().all(|work| *work == "left"), "{work:?}");
        let Content::Photo(photo) = state.content() else {
            return Err("no photo".into());
        };
        let last = photo.pictures.last().ok_or("no picture")?;
        assert!(Arc::ptr_eq(&last.right, &sides.right));
    }
    let editing = state.editing().ok_or("no project")?;
    assert!(!editing.can_undo() && !editing.is_unsaved());
    assert_eq!(*editing.state(), before);
    Ok(())
}

#[test]
fn test_wipe_works_without_a_project() -> Result<(), Box<dyn StdError>> {
    let mut state = with("a.raf", raw_photo()?)?;
    assert!(state.opening_panel().is_some());
    assert!(wipe(&state).is_some());
    // The exposure is at 0, so the sensor stage looks the same. The curve is the last step.
    select(&mut state, 0);
    assert!(work_off(&mut state)?.is_empty() && wipe(&state).is_some());
    select(&mut state, 2);
    assert!(work_off(&mut state)?.is_empty() && wipe(&state).is_none());
    Ok(())
}

#[test]
fn test_left_side_is_dropped_last_and_made_again() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project()?;
    let photo = state.photo.as_mut().ok_or("no photo")?;
    let developed = photo.developed.as_mut().ok_or("not developed")?;
    let all = developed.bytes(&photo.sensor);
    assert_eq!(developed.room_for_reduced(&photo.sensor, all + 100), 100);
    // Without room for reduced images, it still stays.
    developed.limit_left(&photo.sensor, all);
    assert!(developed.left.is_some());
    developed.limit_left(&photo.sensor, all - 1);
    assert!(developed.left.is_none());
    assert_eq!(developed.bytes(&photo.sensor), all - 12 * 8 * 12);
    // Another size needs it again, and both sides come together.
    let (_, before) = wipe(&state).ok_or("no wipe")?;
    state.handle(Event::Room(6.0, 4.0));
    assert_eq!(work_off(&mut state)?, ["reduce"]);
    state.handle(Event::Room(12.0, 8.0));
    assert_eq!(work_off(&mut state)?, ["reduce"]);
    let (_, after) = wipe(&state).ok_or("no wipe")?;
    assert_eq!(after, before);
    Ok(())
}
