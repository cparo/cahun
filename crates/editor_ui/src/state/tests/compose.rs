//! Photos with a frame: how they open, what is shown of them, and what presets do to it.

use editor_core::compose::{ChosenRatio, Compose, Guide, Placed, Ratio};
use editor_core::develop::WhiteBalanceSetting;
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;
use editor_core::part::Part;
use editor_core::sharpening::Sharpening;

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
pub(super) fn photo_of(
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

pub(super) fn compose(text: &str) -> Result<Edit, Box<dyn StdError>> {
    let ratio = ChosenRatio::parse(text).ok_or("no ratio")?;
    let compose = Compose::new(1, Ratio::Of(ratio), Guide::None)?;
    Ok(Edit::new(EditKind::Compose(compose)))
}

pub(super) fn exposure_of(stops: f32) -> Result<Edit, Box<dyn StdError>> {
    Ok(Edit::new(EditKind::Exposure(Exposure::new(1, stops)?)))
}

/// A compose edit that turns by this angle, with the frame placed here.
pub(super) fn turned(
    angle: f32,
    center: [f64; 2],
    size: [f64; 2],
) -> Result<Edit, Box<dyn StdError>> {
    let compose = Compose::default().with_angle(angle)?;
    let compose = compose.with_placed(Some(Placed::new(center, size)?));
    Ok(Edit::new(EditKind::Compose(compose)))
}

/// A window with this photo open from a project, as [`with_project`] has it, but with these edits.
pub(super) fn with_edits(
    sensor: Arc<SensorValues>,
    edits: Vec<Edit>,
) -> Result<State, Box<dyn StdError>> {
    let mut start = PhotoState::opening(&sensor);
    start.chain.edits = edits;
    with_state(sensor, start)
}

/// A window with this photo open from a project, drawn in an area of its own size. Its chain is brightening, whatever is
/// added for the camera's crop, and brightening again.
fn with_project(sensor: Arc<SensorValues>) -> Result<State, Box<dyn StdError>> {
    let mut start = PhotoState::opening(&sensor);
    start.chain.edits[0] = exposure_of(0.5)?;
    start.chain.edits.push(exposure_of(0.25)?);
    with_state(sensor, start)
}

/// A window with this photo open from a project in this state, drawn in an area of 12 x 8 pixels.
pub(super) fn with_state(
    sensor: Arc<SensorValues>,
    start: PhotoState,
) -> Result<State, Box<dyn StdError>> {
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
pub(super) fn select(state: &mut State, step: usize) -> Result<(), Box<dyn StdError>> {
    let middle = (STEP_WIDTH + GAP) * (step as f32 + 0.5);
    state.handle(Event::StripPressed(middle));
    state.handle(Event::StripReleased(None));
    work_off(state)?;
    Ok(())
}

pub(super) fn edits(state: &State) -> Result<Vec<Edit>, &'static str> {
    let editing = state.editing().ok_or("no project")?;
    Ok(editing.state().chain.edits.clone())
}

/// Checks that the newest picture has the photo with these edits in the frame that they give it. While a compose edit is in use, it
/// has more.
pub(super) fn check_shown(
    state: &State,
    edits: &[Edit],
    words: &str,
) -> Result<(), Box<dyn StdError>> {
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    let newest = &photo.pictures.last().ok_or("no picture")?.right;
    let expected = finished_with(state, edits)?;
    if !newest.frame().is_open() {
        assert_eq!(**newest, expected, "{words}");
        return Ok(());
    }
    let part = newest.frame().part_of(&expected.frame());
    let part = part.ok_or("the frame is elsewhere")?;
    let (width, _) = newest.photo();
    let (pixels, _) = newest.bytes().as_chunks::<8>();
    let rows = (part.top..part.bottom()).map(|row| &pixels[row * width as usize..]);
    let pixels = rows.flat_map(|row| &row[part.left..part.right()]);
    let pixels: Vec<u8> = pixels.flatten().copied().collect();
    assert_eq!(expected.bytes(), pixels, "{words}");
    Ok(())
}

/// What is shown of the finished image, by its full size and the frame of the newest picture.
pub(super) fn framed(state: &State) -> Result<(Size, Part), &'static str> {
    let Content::Photo(photo) = state.content() else {
        return Err("no photo");
    };
    let newest = photo.pictures.last().ok_or("no picture")?;
    Ok((photo.full, newest.right.frame().part()))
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
        let size = (frame.width as u32, frame.height as u32);
        assert_eq!(framed(&state)?, (size, frame));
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
    // While the compose edit is in use, the whole photo is shown with the frame over it.
    let changes = [
        (Event::EditEnabled(false), None),
        (Event::EditEnabled(true), Some(SQUARE)),
        (Event::EditRemoved, None),
        (Event::Undo, Some(SQUARE)),
        (Event::Redo, None),
        (Event::EditAdded(NewEdit::Compose), Some(SQUARE)),
    ];
    for (event, expected) in changes {
        let words = format!("{event:?}");
        state.handle(event);
        // Until the next picture is there, the last one stays as it was.
        framed(&state)?;
        work_off(&mut state)?;
        assert_eq!(framed(&state)?, whole, "{words}");
        let Content::Photo(photo) = state.content() else {
            return Err("no photo".into());
        };
        let frame = photo.compose.and_then(|compose| compose.frame);
        assert_eq!(frame, expected, "{words}");
        check_shown(&state, &edits(&state)?, &words)?;
    }
    select(&mut state, 1)?;
    assert_eq!(framed(&state)?, square);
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
        assert_eq!(left.frame().part(), SQUARE);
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
    assert_eq!(left.frame(), sides.right.frame());
    assert_eq!(left.frame().part(), SQUARE);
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
pub(super) fn apply_edits(state: &mut State, edits: Vec<Edit>) -> Result<(), Box<dyn StdError>> {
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
    // A project without one gets that of the camera, as a new one does, with the guide last used.
    select(&mut state, 1)?;
    state.handle(Event::EditRemoved);
    apply_edits(&mut state, vec![brighter.clone()])?;
    let EditKind::Compose(camera) = as_shot.kind else {
        return Err("no compose edit".into());
    };
    let as_shot = Edit::new(EditKind::Compose(camera.with_guide(Guide::None)));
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

#[test]
fn test_turned_photo_is_shown_as_an_export_has_it() -> Result<(), Box<dyn StdError>> {
    let sharpening = || Edit::new(EditKind::Sharpening(Sharpening::default()));
    for (compose, expected) in [
        (vec![turned(10.0, [6.0, 4.0], [9.0, 6.0])?], (9, 6)),
        (vec![turned(90.0, [5.0, 4.0], [7.0, 8.0])?], (7, 8)),
        (
            vec![
                turned(-12.0, [6.0, 4.0], [9.0, 6.0])?,
                turned(7.0, [6.0, 4.0], [7.0, 4.0])?,
            ],
            (7, 4),
        ),
    ] {
        // Brighter, sharper and brighter again, with the first frame after one edit and the second after three.
        let mut chain = vec![exposure_of(0.5)?, sharpening(), exposure_of(0.25)?];
        for (place, edit) in [1, 3].into_iter().zip(&compose) {
            chain.insert(place, edit.clone());
        }
        let mut state = with_edits(photo((3, 2))?, chain.clone())?;
        assert_eq!(framed(&state)?.0, expected);
        for step in 0..=chain.len() {
            select(&mut state, step)?;
            let words = format!("{expected:?}, step {step}");
            let Content::Photo(photo) = state.content() else {
                return Err("no photo".into());
            };
            let newest = photo.pictures.last().ok_or("no picture")?;
            if newest.right.frame().is_open() {
                // A compose edit in use, which has tests of its own (`composing`).
                assert!(photo.compose.is_some() && wipe(&state).is_none());
                continue;
            }
            assert_eq!(*newest.right, finished_with(&state, &chain)?, "{words}");
            let Some((_, sides)) = wipe(&state) else {
                // Only where the edits after this one change nothing but the frame, or there are none.
                let is_compose = |edit: &Edit| matches!(edit.kind, EditKind::Compose(_));
                let later = &chain[step..];
                assert!(later.iter().all(is_compose), "{words}");
                continue;
            };
            // The left side is in the finished frame, and turned as it is.
            let later = chain[step..].iter();
            let later = later.filter(|edit| matches!(edit.kind, EditKind::Compose(_)));
            let before: Vec<Edit> = chain[..step].iter().chain(later).cloned().collect();
            let left = sides.left.ok_or("no left side")?;
            assert_eq!(left.frame(), sides.right.frame(), "{words}");
            assert_eq!(*left, finished_with(&state, &before)?, "{words}");
        }
    }
    Ok(())
}

#[test]
fn test_strip_shows_each_step_in_its_own_frame() -> Result<(), Box<dyn StdError>> {
    let edits = vec![
        exposure_of(0.5)?,
        turned(90.0, [36.0, 24.0], [30.0, 60.0])?,
        turned(-8.0, [36.0, 24.0], [36.0, 12.0])?,
    ];
    let state = with_edits(photo_of(72, 48, (3, 2))?, edits)?;
    let strip = state.strip().ok_or("no strip")?;
    let shapes: Result<Vec<_>, &'static str> = strip
        .steps
        .iter()
        .map(|step| {
            let (width, height) = step.picture.as_ref().ok_or("no picture")?.photo();
            Ok(f64::from(width) / f64::from(height))
        })
        .collect();
    for (found, expected) in shapes?.iter().zip([1.5, 1.5, 0.5, 3.0]) {
        assert!((found - expected).abs() < 0.15, "{found}, {expected}");
    }
    Ok(())
}

#[test]
fn test_picker_finds_the_place_in_a_turned_photo() -> Result<(), Box<dyn StdError>> {
    for angle in [90.0, 180.0, 35.0, -120.0] {
        let sensor = photo_of(72, 48, (3, 2))?;
        let compose = turned(angle, [40.0, 22.0], [24.0, 20.0])?;
        let mut state = with_edits(sensor, vec![exposure_of(0.5)?, compose])?;
        let developed = state
            .photo
            .as_ref()
            .and_then(|photo| photo.developed.as_ref());
        let stage = Arc::clone(&developed.ok_or("not developed")?.stage);
        select(&mut state, 0)?;
        state.handle(Event::PickerToggled);
        // 8 pixels to the right of the frame's middle, and 4 above it.
        state.handle(Event::PlacePicked((20, 6)));
        // Turned back around that middle, by plain trigonometry.
        let (sin, cos) = f64::from(angle).to_radians().sin_cos();
        let (right, down) = (8.5, -3.5);
        let (x, y) = (
            40.0 + cos * right + sin * down,
            22.0 - sin * right + cos * down,
        );
        // The frame starts at a whole pixel of the turned photo, so its middle can be half a pixel away.
        let near: Result<Vec<_>, _> = (-1..=1)
            .flat_map(|down| (-1..=1).map(move |right| (f64::from(right), f64::from(down))))
            .map(|(right, down)| ((x + right) as usize, (y + down) as usize))
            .map(|place| stage.neutral_light(place).map(WhiteBalanceSetting::Light))
            .collect();
        let near = near?;
        let editing = state.editing().ok_or("no project")?;
        let found = editing.state().sensor_stage.white_balance;
        assert!(near.contains(&found), "{angle}: {found:?}");
        let unturned = WhiteBalanceSetting::Light(stage.neutral_light((40 + 8, 22 - 4))?);
        assert!(!near.contains(&unturned), "{angle}");
    }
    Ok(())
}
