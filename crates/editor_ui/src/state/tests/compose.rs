//! Photos with a frame: how they open, what is shown of them, and what presets do to it.

use editor_core::compose::{ChosenRatio, Compose, Guide, Ratio};
use editor_core::develop::WhiteBalanceSetting;
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;

use super::presets::{apply, file};
use super::wipe::{finished_with, wipe, work_off};
use super::*;
use crate::files::CheckedPreset;
use crate::kinds::NewEdit;
use crate::strip::{GAP, STEP_WIDTH};

/// A photo of 12 x 8 pixels that gets redder to the right, with this ratio set in the camera.
fn photo(ratio: (u32, u32)) -> Result<Arc<SensorValues>, SensorError> {
    photo_of(12, 8, ratio)
}

/// The same with this width and height.
fn photo_of(
    width: usize,
    height: usize,
    ratio: (u32, u32),
) -> Result<Arc<SensorValues>, SensorError> {
    let even = sensor_of(width, height, ratio)?;
    let calibration = *even.calibration();
    let value = |at| match calibration.layout.color(at / width, at % width) {
        FilterColor::Red => 80 + (20 * (at % width) / width) as u16,
        FilterColor::Green => 200,
        FilterColor::Blue => 106,
    };
    let values = (0..width * height).map(value).collect();
    SensorValues::new(values, width, even.crop(), calibration).map(Arc::new)
}

/// The square in the middle of it.
const SQUARE: Part = Part {
    left: 2,
    top: 0,
    width: 8,
    height: 8,
};

fn compose(text: &str) -> Result<Edit, Box<dyn StdError>> {
    let ratio = ChosenRatio::parse(text).ok_or("no ratio")?;
    let compose = Compose::new(1, Ratio::Of(ratio), Guide::None)?;
    Ok(Edit::new(EditKind::Compose(compose)))
}

fn exposure_of(stops: f32) -> Result<Edit, Box<dyn StdError>> {
    Ok(Edit::new(EditKind::Exposure(Exposure::new(1, stops)?)))
}

/// A window with this photo open from a project, drawn in an area of its own size. Its chain is brightening, whatever is
/// added for the camera's crop, and brightening again.
fn with_project(sensor: Arc<SensorValues>) -> Result<State, Box<dyn StdError>> {
    let mut start = PhotoState::opening(&sensor);
    start.chain.edits[0] = exposure_of(0.5)?;
    start.chain.edits.push(exposure_of(0.25)?);
    let mut state = State::new();
    state.handle(Event::Room(12.0, 8.0));
    state.handle(Event::StripRoom(2000.0));
    let id = open(&mut state, "a.cahun")?;
    let opened = Opened {
        sensor,
        ..project_photo("a.cahun", start)?
    };
    let (_, work) = developing(read(&mut state, id, opened))?;
    state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
    work_off(&mut state)?;
    Ok(state)
}

/// Selects the step with this number, where the sensor stage is 0, and draws what that needs.
fn select(state: &mut State, step: usize) -> Result<(), Box<dyn StdError>> {
    let middle = (STEP_WIDTH + GAP) * (step as f32 + 0.5);
    state.handle(Event::StripPressed(middle));
    state.handle(Event::StripReleased(None));
    work_off(state)?;
    Ok(())
}

fn edits(state: &State) -> Result<Vec<Edit>, &'static str> {
    let editing = state.editing().ok_or("no project")?;
    Ok(editing.state().chain.edits.clone())
}

/// What is shown of the finished image, by its full size and the frame of the newest picture.
fn framed(state: &State) -> Result<(Size, Part), &'static str> {
    let Content::Photo(photo) = state.content() else {
        return Err("no photo");
    };
    let newest = photo.pictures.last().ok_or("no picture")?;
    Ok((photo.full, newest.right.frame()))
}

#[test]
fn test_photo_cropped_in_the_camera_opens_with_that_frame() -> Result<(), Box<dyn StdError>> {
    for (ratio, frame, names) in [
        ((1, 1), SQUARE, vec!["Exposure", "Tone curve", "Compose"]),
        ((3, 2), Part::whole((12, 8)), vec!["Exposure", "Tone curve"]),
    ] {
        let mut state = State::new();
        state.handle(Event::Room(12.0, 8.0));
        let id = open(&mut state, "a.raf")?;
        let opened = Opened {
            sensor: photo(ratio)?,
            ..raw_photo()?
        };
        let (_, work) = developing(read(&mut state, id, opened))?;
        state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
        work_off(&mut state)?;
        assert_eq!(framed(&state)?, (full_size(frame), frame));
        let strip = state.strip().ok_or("no strip")?;
        let found: Vec<_> = strip.steps.iter().skip(1).map(|step| step.name).collect();
        assert_eq!(found, names);
    }
    Ok(())
}

#[test]
fn test_skipping_removing_and_undoing_change_the_frame() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project(photo((1, 1))?)?;
    let whole = ((12, 8), Part::whole((12, 8)));
    let square = ((8, 8), SQUARE);
    assert_eq!(framed(&state)?, square);
    select(&mut state, 3)?;
    let changes = [
        (Event::EditEnabled(false), whole),
        (Event::EditEnabled(true), square),
        (Event::EditRemoved, whole),
        (Event::Undo, square),
        (Event::Redo, whole),
        (Event::EditAdded(NewEdit::Compose), square),
    ];
    for (event, expected) in changes {
        let words = format!("{event:?}");
        state.handle(event);
        // Until the next picture is there, the last one stays as it was.
        framed(&state)?;
        work_off(&mut state)?;
        assert_eq!(framed(&state)?, expected, "{words}");
        let Content::Photo(photo) = state.content() else {
            return Err("no photo".into());
        };
        let newest = photo.pictures.last().ok_or("no picture")?;
        assert_eq!(
            *newest.right,
            finished_with(&state, &edits(&state)?)?,
            "{words}"
        );
    }
    Ok(())
}

#[test]
fn test_both_sides_of_the_wipe_have_the_finished_frame() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project(photo((1, 1))?)?;
    let edits = edits(&state)?;
    let frame = edits[2].clone();
    for (step, before) in [
        (0, vec![frame.clone()]),
        (1, vec![edits[0].clone(), frame.clone()]),
        (2, vec![edits[0].clone(), edits[1].clone(), frame]),
    ] {
        select(&mut state, step)?;
        let (_, sides) = wipe(&state).ok_or("no wipe")?;
        let left = sides.left.ok_or("no left side")?;
        assert_eq!(left.frame(), SQUARE);
        assert_eq!(*left, finished_with(&state, &before)?, "{step}");
        assert_eq!(*sides.right, finished_with(&state, &edits)?, "{step}");
    }
    // None while the compose edit itself is selected, and after the last step.
    for step in [3, 4] {
        select(&mut state, step)?;
        assert!(wipe(&state).is_none(), "{step}");
    }
    // A moving control keeps the frame, in the quick preview too.
    select(&mut state, 1)?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    assert_eq!(work_off(&mut state)?, ["quick"]);
    let (_, sides) = wipe(&state).ok_or("no wipe")?;
    let left = sides.left.ok_or("no left side")?;
    assert_eq!((left.frame(), sides.right.frame()), (SQUARE, SQUARE));
    assert_eq!(sides.right.photo(), (8, 8));
    Ok(())
}

#[test]
fn test_picker_takes_the_place_within_the_frame() -> Result<(), Box<dyn StdError>> {
    let mut state = with_project(photo_of(72, 48, (1, 1))?)?;
    let developed = state
        .photo
        .as_ref()
        .and_then(|photo| photo.developed.as_ref());
    let stage = Arc::clone(&developed.ok_or("not developed")?.stage);
    select(&mut state, 0)?;
    state.handle(Event::PickerToggled);
    state.handle(Event::PlacePicked((20, 24)));
    // The frame starts 12 columns further right than the photo.
    let light = stage.neutral_light((32, 24))?;
    assert_ne!(light, stage.neutral_light((20, 24))?);
    let editing = state.editing().ok_or("no project")?;
    let found = editing.state().sensor_stage.white_balance;
    assert_eq!(found, WhiteBalanceSetting::Light(light));
    Ok(())
}

/// Applies a preset with these edits to the open project, and draws the photo with it.
fn apply_edits(state: &mut State, edits: Vec<Edit>) -> Result<(), Box<dyn StdError>> {
    let id = state.photo.as_ref().ok_or("no photo")?.id;
    let mut preset = PhotoState::default();
    preset.chain.edits = edits;
    let preset = CheckedPreset {
        file: file("one"),
        state: preset,
        mistakes: Vec::new(),
    };
    apply(state, id, "one", Ok(preset))?;
    work_off(state)?;
    Ok(())
}

#[test]
fn test_apply_keeps_the_compose_edit_of_the_project() -> Result<(), Box<dyn StdError>> {
    let brighter = exposure_of(1.0)?;
    let mut state = with_project(photo((1, 1))?)?;
    let as_shot = edits(&state)?[2].clone();
    // Skipped, it stays so.
    select(&mut state, 3)?;
    state.handle(Event::EditEnabled(false));
    apply_edits(&mut state, vec![brighter.clone()])?;
    let skipped = Edit {
        enabled: false,
        ..as_shot.clone()
    };
    assert_eq!(edits(&state)?, [brighter.clone(), skipped]);
    assert_eq!(framed(&state)?.0, (12, 8));
    // A preset with one of its own replaces it, and the ratio follows the photo.
    apply_edits(&mut state, vec![compose("2:3")?, brighter.clone()])?;
    assert_eq!(edits(&state)?, [compose("3:2")?, brighter.clone()]);
    // A project without one gets that of the camera, as a new one does.
    select(&mut state, 1)?;
    state.handle(Event::EditRemoved);
    apply_edits(&mut state, vec![brighter.clone()])?;
    assert_eq!(edits(&state)?, [brighter.clone(), as_shot]);
    assert_eq!(framed(&state)?, ((8, 8), SQUARE));
    // Nothing is added to a photo that was not cropped.
    let mut state = with_project(photo((3, 2))?)?;
    apply_edits(&mut state, vec![brighter.clone()])?;
    assert_eq!(edits(&state)?, [brighter]);
    Ok(())
}

#[test]
fn test_old_project_of_a_cropped_photo_opens_as_it_was() -> Result<(), Box<dyn StdError>> {
    let sensor = photo((1, 1))?;
    assert!(Framing::of(&sensor).is_cropped());
    let mut state = State::new();
    state.handle(Event::Room(12.0, 8.0));
    let id = open(&mut state, "a.cahun")?;
    let opened = Opened {
        sensor,
        ..project_photo("a.cahun", PhotoState::starting(0.72))?
    };
    let (_, work) = developing(read(&mut state, id, opened))?;
    state.handle(Event::Developed(id, Ok(work.run(&Workers::all())?)));
    // Nothing is saved either.
    assert!(!work_off(&mut state)?.contains(&"save"));
    assert_eq!(edits(&state)?, PhotoState::starting(0.72).chain.edits);
    assert_eq!(framed(&state)?, ((12, 8), Part::whole((12, 8))));
    Ok(())
}
