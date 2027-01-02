//! Turning the photo with the protractor: what becomes of the pivot, the frame and the view.

use editor_core::compose::{Placed, Ratio};
use editor_core::edit::Edit;
use editor_core::frame::Framing;
use editor_core::placing::Placing;

use super::compose::{apply_edits, check_shown, compose, edits, exposure_of, select, turned};
use super::composing::{
    CORNER, INSIDE, Tested, can_undo, drag, edit_at, shown_photo, view, with, with_all,
};
use super::wipe::work_off;
use super::*;
use crate::compose_view::Screen;
use crate::kinds::NewEdit;

/// A compose edit whose frame is small enough to have room on all sides.
fn small(angle: f32) -> Result<Edit, Box<dyn StdError>> {
    turned(angle, [36.0, 24.0], [20.0, 12.0])
}

/// The same window in an area of 60 x 50 pixels with the protractor shown, so that the photo is reduced to fit.
fn straightening(edit: Edit) -> Result<State, Box<dyn StdError>> {
    let mut state = with(edit, 2)?;
    state.handle(Event::Room(60.0, 50.0));
    state.handle(Event::StraighteningToggled);
    work_off(&mut state)?;
    Ok(state)
}

fn is_straightening(state: &State) -> bool {
    state.editing().is_some_and(Editing::is_straightening)
}

/// How the newest picture lies on the screen.
fn screen(state: &State) -> Result<Screen, &'static str> {
    let ShownPhoto {
        full, zoom, scale, ..
    } = shown_photo(state)?;
    let room = physical_room(state.room, state.scale);
    Ok(Screen::new(&zoom, full, room, scale))
}

/// Where the pivot is on the screen.
fn pivot_seen(state: &State) -> Result<[f64; 2], &'static str> {
    let place = view(state)?.beside_pivot(&screen(state)?, (0.0, 0.0));
    Ok(place.ok_or("no protractor")?.map(|side| -side))
}

/// Where the middle of the frame is on the screen, and how large that is there.
fn frame_seen(state: &State) -> Result<([f64; 2], [f64; 2]), &'static str> {
    let (screen, part) = (screen(state)?, view(state)?.frame.ok_or("no frame")?);
    let [from, _, to, _] = part.corners();
    // A place in the picture goes back to where it was, so this finds where it is.
    let [x, y] = screen.picture_place((0.0, 0.0));
    let [right, down] = screen.picture_place((1.0, 1.0));
    let of = |place: [f64; 2]| [(place[0] - x) / (right - x), (place[1] - y) / (down - y)];
    let (from, to) = (of(from), of(to));
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    Ok((middle, [0, 1].map(|axis| to[axis] - from[axis])))
}

fn is_close(one: [f64; 2], other: [f64; 2], most: f64) -> bool {
    (one[0] - other[0]).hypot(one[1] - other[1]) <= most
}

/// A place 200 pixels from the pivot, this many degrees clockwise from the right.
fn at(degrees: f64) -> [f64; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [200.0 * cos, 200.0 * sin]
}

/// Moves the pivot by this much in pixels of the picture.
fn move_pivot(state: &mut State, by: [f64; 2]) {
    let start = [30.0, 20.0];
    state.handle(Event::ProtractorPressed(Hand::Pivot, start));
    let to = [start[0] + by[0], start[1] + by[1]];
    state.handle(Event::ProtractorDragged(Hand::Pivot, to));
    state.handle(Event::ProtractorReleased(Hand::Pivot, Some(to)));
}

/// Turns the photo from one direction to another in a single drag.
fn turn(state: &mut State, from: f64, to: f64) {
    state.handle(Event::ProtractorPressed(Hand::Turn, at(from)));
    state.handle(Event::ProtractorReleased(Hand::Turn, Some(at(to))));
}

#[test]
fn test_a_turn_is_one_change_and_keeps_pivot_and_frame_still() -> Tested {
    let mut state = straightening(small(0.0)?)?;
    let before = edit_at(&state, 1)?;
    move_pivot(&mut state, [6.0, 4.0]);
    let (pivot, (frame, size)) = (pivot_seen(&state)?, frame_seen(&state)?);
    state.handle(Event::ProtractorPressed(Hand::Turn, at(170.0)));
    for (to, expected) in [
        (172.0, 2.0),
        (180.5, 10.5),
        (-176.0, 14.0),
        (165.0, -5.0),
        (174.0, 4.0),
    ] {
        state.handle(Event::ProtractorDragged(Hand::Turn, at(to)));
        assert!((edit_at(&state, 1)?.angle() - expected).abs() < 1e-3);
        // Before the new picture is there, and after that.
        for _ in 0..2 {
            assert!(view(&state)?.is_turning);
            assert!(is_close(pivot_seen(&state)?, pivot, 1e-6), "{to}");
            let (middle, now) = frame_seen(&state)?;
            assert!(is_close(middle, frame, 1.2), "{to}: {middle:?}, {frame:?}");
            assert!(is_close(now, size, 0.3), "{to}: {now:?}, {size:?}");
            work_off(&mut state)?;
        }
        assert_eq!(shown_photo(&state)?.zoom.level(), Level::Fit);
    }
    // A key that is let go in the middle of it ends nothing.
    state.handle(Event::AdjustmentFinished);
    assert!(view(&state)?.is_turning);
    state.handle(Event::ProtractorReleased(Hand::Turn, Some(at(174.0))));
    assert!(!view(&state)?.is_turning);
    // The photo is fitted again together with its next picture.
    assert!(is_close(pivot_seen(&state)?, pivot, 1e-6));
    assert_eq!(work_off(&mut state)?, ["save", "quick", "exact"]);
    assert_eq!(shown_photo(&state)?.zoom, Zoom::default());
    check_unreduced(&mut state)?;
    state.handle(Event::Undo);
    assert_eq!(edit_at(&state, 1)?, before);
    assert!(!can_undo(&state) && is_straightening(&state));
    state.handle(Event::Redo);
    assert!((edit_at(&state, 1)?.angle() - 4.0).abs() < 1e-3);
    Ok(())
}

#[test]
fn test_turning_back_gives_the_same_frame() -> Tested {
    let mut state = straightening(small(3.0)?)?;
    move_pivot(&mut state, [-9.0, 5.0]);
    let before = edits(&state)?;
    // Within one drag nothing is changed at all, and a picture can stay that was there before.
    state.handle(Event::ProtractorPressed(Hand::Turn, at(20.0)));
    for to in [50.0, -140.0, 7.0, 20.0] {
        state.handle(Event::ProtractorDragged(Hand::Turn, at(to)));
        work_off(&mut state)?;
    }
    state.handle(Event::ProtractorReleased(Hand::Turn, None));
    assert_eq!(edits(&state)?, before);
    assert!(!can_undo(&state) && work_off(&mut state)?.is_empty());
    // With the protractor and back with the slider or the field, as long as the protractor is there.
    type Back = fn(&mut State);
    let ways: [Back; 3] = [
        |state| turn(state, 30.0, 10.0),
        |state| {
            state.handle(Event::NumberMoved(Number::Angle, 100.0));
            state.handle(Event::NumberMoved(Number::Angle, 30.0));
            state.handle(Event::AdjustmentFinished);
        },
        |state| {
            state.handle(Event::NumberTyped(Number::Angle, "3".to_owned()));
            state.handle(Event::NumberEntered);
        },
    ];
    for (number, back) in ways.into_iter().enumerate() {
        turn(&mut state, 10.0, 30.0);
        assert_ne!(edits(&state)?[1], before[1]);
        work_off(&mut state)?;
        back(&mut state);
        assert_eq!(edits(&state)?, before, "{number}");
        work_off(&mut state)?;
    }
    Ok(())
}

#[test]
fn test_the_slider_without_the_protractor_leaves_the_placed_frame() -> Tested {
    // It fills the photo, so it gets smaller in between.
    let mut state = straightening(turned(0.0, [36.0, 24.0], [72.0, 48.0])?)?;
    move_pivot(&mut state, [20.0, 10.0]);
    turn(&mut state, 0.0, 12.0);
    let placed = edit_at(&state, 1)?.placed();
    state.handle(Event::StraighteningToggled);
    assert!(!is_straightening(&state) && view(&state)?.pivot.is_none());
    work_off(&mut state)?;
    for place in [50.0, 0.0] {
        state.handle(Event::NumberMoved(Number::Angle, place));
        // The grid shows, and then the photo is held too.
        assert!(view(&state)?.is_turning);
        work_off(&mut state)?;
        assert_eq!(edit_at(&state, 1)?.placed(), placed);
    }
    state.handle(Event::AdjustmentFinished);
    assert!(!view(&state)?.is_turning);
    work_off(&mut state)?;
    assert_eq!(
        view(&state)?.frame.map(|frame| frame.size()),
        Some((72, 48))
    );
    Ok(())
}

#[test]
fn test_moving_the_pivot_changes_and_saves_nothing() -> Tested {
    for edit in [small(7.0)?, compose("1:1")?] {
        let mut state = straightening(edit)?;
        let (before, pictures) = (edits(&state)?, shown_photo(&state)?.pictures);
        let middle = pivot_seen(&state)?;
        assert!(is_close(middle, frame_seen(&state)?.0, 1e-6));
        for by in [[3.0, 2.0], [-500.0, 0.0], [700.0, 900.0], [-10.0, -4.0]] {
            move_pivot(&mut state, by);
            assert!(!view(&state)?.is_turning);
            assert!(work_off(&mut state)?.is_empty());
            let now = shown_photo(&state)?.pictures;
            assert!(Arc::ptr_eq(&now[0].right, &pictures[0].right));
            // It stays on the photo.
            let editing = state.editing().ok_or("no project")?;
            let [x, y] = editing.pivot().ok_or("no pivot")?;
            assert!((-1e-6..=72.000_001).contains(&x) && (-1e-6..=48.000_001).contains(&y));
        }
        let editing = state.editing().ok_or("no project")?;
        assert!(!editing.can_undo() && !editing.is_unsaved() && !editing.is_moving());
        assert_eq!(edits(&state)?, before);
        // Where it was pressed does not count, only how far it was moved.
        let seen = pivot_seen(&state)?;
        state.handle(Event::ProtractorPressed(Hand::Pivot, [1.0, 2.0]));
        state.handle(Event::ProtractorDragged(Hand::Pivot, [1.0, 2.0]));
        assert!(is_close(pivot_seen(&state)?, seen, 1e-6));
        // Escape puts it back.
        state.handle(Event::ProtractorDragged(Hand::Pivot, [-9.0, -8.0]));
        assert!(!is_close(pivot_seen(&state)?, seen, 1.0));
        state.handle(Event::Escaped);
        state.handle(Event::ProtractorDragged(Hand::Pivot, [5.0, 5.0]));
        state.handle(Event::ProtractorReleased(Hand::Pivot, Some([5.0, 5.0])));
        assert!(is_close(pivot_seen(&state)?, seen, 1e-6));
        // Turned on again, it is in the middle of the frame.
        state.handle(Event::StraighteningToggled);
        state.handle(Event::StraighteningToggled);
        assert!(is_close(pivot_seen(&state)?, middle, 1e-6));
    }
    Ok(())
}

#[test]
fn test_a_turn_that_is_interrupted_leaves_nothing_held() -> Tested {
    let mut state = straightening(small(0.0)?)?;
    let before = edits(&state)?;
    let begin = |state: &mut State| {
        state.handle(Event::ProtractorPressed(Hand::Turn, at(0.0)));
        state.handle(Event::ProtractorDragged(Hand::Turn, at(9.0)));
    };
    // What the pointer still does then has no effect.
    let go_on = |state: &mut State| {
        state.handle(Event::ProtractorDragged(Hand::Turn, at(60.0)));
        state.handle(Event::ProtractorReleased(Hand::Turn, Some(at(70.0))));
    };
    begin(&mut state);
    work_off(&mut state)?;
    state.handle(Event::Escaped);
    go_on(&mut state);
    assert_eq!(edits(&state)?, before);
    assert!(!can_undo(&state) && !view(&state)?.is_turning);
    // Undoing takes the movement back, and redoing makes it again.
    begin(&mut state);
    state.handle(Event::Undo);
    go_on(&mut state);
    assert_eq!(edits(&state)?, before);
    state.handle(Event::Redo);
    assert!((edit_at(&state, 1)?.angle() - 9.0).abs() < 1e-3);
    state.handle(Event::Undo);
    assert!(is_straightening(&state));
    // The export gets the photo as far as it was turned.
    begin(&mut state);
    state.handle(Event::ExportAsked);
    assert!(state.export_panel().is_some() && !view(&state)?.is_turning);
    go_on(&mut state);
    state.handle(Event::StraighteningToggled);
    assert!(is_straightening(&state));
    assert!((edit_at(&state, 1)?.angle() - 9.0).abs() < 1e-3);
    state.handle(Event::ExportPanelClosed);
    // On the pivot, the pointer has no direction.
    let now = edits(&state)?;
    state.handle(Event::ProtractorPressed(Hand::Turn, [0.0; 2]));
    state.handle(Event::ProtractorDragged(Hand::Turn, at(70.0)));
    state.handle(Event::ProtractorReleased(Hand::Turn, None));
    assert_eq!(edits(&state)?, now);
    Ok(())
}

#[test]
fn test_straightening_ends_with_the_edit_it_was_for() -> Tested {
    let start = || -> Result<State, Box<dyn StdError>> {
        let chain = vec![small(2.0)?, exposure_of(0.5)?, small(-3.0)?, small(1.0)?];
        let mut state = with_all(chain, 1)?;
        state.handle(Event::EditAdded(NewEdit::Compose));
        state.handle(Event::EditRemoved);
        select(&mut state, 3)?;
        assert!(!is_straightening(&state));
        state.handle(Event::StraighteningToggled);
        assert!(is_straightening(&state));
        Ok(state)
    };
    type Leave = fn(&mut State) -> Tested;
    let ways: [Leave; 7] = [
        |state| select(state, 1),
        |state| select(state, 0),
        |state| {
            // The next edit is a compose edit too, and gets the same place.
            state.handle(Event::EditRemoved);
            Ok(())
        },
        |state| {
            state.handle(Event::EditAdded(NewEdit::Exposure));
            Ok(())
        },
        |state| {
            // That brings back the edit that was removed at first.
            state.handle(Event::Undo);
            Ok(())
        },
        |state| apply_edits(state, vec![exposure_of(1.0)?]),
        |state| {
            state.handle(Event::StraighteningToggled);
            Ok(())
        },
    ];
    for (number, leave) in ways.into_iter().enumerate() {
        let mut state = start()?;
        leave(&mut state)?;
        assert!(!is_straightening(&state), "{number}");
        select(&mut state, 3)?;
        assert!(!is_straightening(&state), "{number}");
    }
    // A skipped edit has no protractor, and the frame can be dragged only without it.
    let mut state = start()?;
    state.handle(Event::EditEnabled(false));
    assert!(!is_straightening(&state) && view(&state)?.pivot.is_none());
    let before = edits(&state)?;
    turn(&mut state, 0.0, 20.0);
    assert_eq!(edits(&state)?, before);
    Ok(())
}

#[test]
fn test_a_zoomed_photo_stays_where_it_is_after_a_turn() -> Tested {
    let mut state = straightening(small(0.0)?)?;
    state.handle(Event::Room(30.0, 20.0));
    state.handle(Event::ZoomedTo(Level::Full));
    work_off(&mut state)?;
    move_pivot(&mut state, [3.0, -2.0]);
    let pivot = pivot_seen(&state)?;
    state.handle(Event::ProtractorPressed(Hand::Turn, at(0.0)));
    for to in [3.0, 11.0, 6.0] {
        state.handle(Event::ProtractorDragged(Hand::Turn, at(to)));
        // The view belongs to the protractor now.
        state.handle(Event::PhotoScrolled(5.0, 5.0));
        state.handle(Event::ZoomedTo(Level::Fit));
        work_off(&mut state)?;
        assert!(is_close(pivot_seen(&state)?, pivot, 1e-6), "{to}");
        assert_eq!(state.zoom_level(), Some(Level::Full));
    }
    state.handle(Event::ProtractorDragged(Hand::Turn, at(8.0)));
    state.handle(Event::ProtractorReleased(Hand::Turn, None));
    assert!(is_close(pivot_seen(&state)?, pivot, 1e-6));
    work_off(&mut state)?;
    // On whole pixels again.
    assert!(is_close(pivot_seen(&state)?, pivot, 0.75));
    // The same goes for an angle that is typed.
    state.handle(Event::NumberTyped(Number::Angle, "-4".to_owned()));
    state.handle(Event::NumberEntered);
    assert!(!view(&state)?.is_turning);
    work_off(&mut state)?;
    assert!(is_close(pivot_seen(&state)?, pivot, 1.5));
    state.handle(Event::PhotoScrolled(-5.0, 0.0));
    assert!(!is_close(pivot_seen(&state)?, pivot, 3.0));
    Ok(())
}

#[test]
fn test_the_photo_is_let_go_after_a_turn_at_every_level() -> Tested {
    for level in [
        Level::Fit,
        Level::Half,
        Level::Full,
        Level::Double,
        Level::Quadruple,
    ] {
        for room in [(60.0, 50.0), (31.0, 17.0)] {
            let mut state = straightening(small(0.0)?)?;
            state.handle(Event::Room(room.0, room.1));
            state.handle(Event::ZoomedTo(level));
            work_off(&mut state)?;
            move_pivot(&mut state, [4.3, -2.6]);
            turn(&mut state, 0.0, 11.7);
            work_off(&mut state)?;
            assert!(due(&mut state).is_empty());
            // Only a photo that is held can lie between two pixels.
            let photo = shown_photo(&state)?;
            let room = physical_room(state.room, state.scale);
            let (corner, _) = photo.zoom.exact_place(photo.full, room);
            assert!(
                corner.iter().all(|side| side.fract() == 0.0),
                "{level:?}: {corner:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn test_turning_a_waiting_edit_places_its_frame() -> Tested {
    let mut state = straightening(compose("1:1")?)?;
    assert!(view(&state)?.is_proposal);
    turn(&mut state, 0.0, 15.0);
    work_off(&mut state)?;
    let placed = edit_at(&state, 1)?.placed();
    assert_eq!(placed, Some(Placed::new([36.0, 24.0], [48.0, 48.0])?));
    assert!(!view(&state)?.is_proposal);
    state.handle(Event::Undo);
    assert!(view(&state)?.is_proposal && !can_undo(&state));
    Ok(())
}

#[test]
fn test_no_series_of_actions_moves_the_pivot_or_loses_a_change() -> Tested {
    let mut numbers = 128_u64;
    let mut dice = |end: u64| {
        numbers = numbers.wrapping_mul(6_364_136_223_846_793_005);
        numbers = numbers.wrapping_add(1_442_695_040_888_963_407);
        (numbers >> 33) % end
    };
    for series in 0..6 {
        let first = [
            small(0.0)?,
            compose("2:3")?,
            turned(11.0, [70.0, 3.0], [40.0, 30.0])?,
        ][series % 3]
            .clone();
        let chain = vec![turned(-6.0, [36.0, 24.0], [60.0, 40.0])?, first];
        let mut state = with_all(chain, 2)?;
        let framing = Framing::of(&state.photo.as_ref().ok_or("no photo")?.sensor);
        state.handle(Event::StraighteningToggled);
        let before = edits(&state)?;
        for _ in 0..40 {
            if dice(4) == 0 {
                work_off(&mut state)?;
            }
            let (one, other) = (dice(360) as f64, dice(360) as f64);
            match dice(9) {
                0..3 => {
                    state.handle(Event::ProtractorPressed(Hand::Turn, at(one)));
                    due(&mut state);
                    let pivot = pivot_seen(&state)?;
                    for to in [other, one + 2.0] {
                        state.handle(Event::ProtractorDragged(Hand::Turn, at(to)));
                        assert!(is_close(pivot_seen(&state)?, pivot, 1e-6));
                        work_off(&mut state)?;
                        assert!(is_close(pivot_seen(&state)?, pivot, 1e-6));
                    }
                    let end = (dice(3) > 0).then(|| at(other));
                    state.handle(Event::ProtractorReleased(Hand::Turn, end));
                }
                3 => move_pivot(&mut state, [one / 9.0 - 20.0, other / 9.0 - 20.0]),
                4 => {
                    state.handle(Event::NumberMoved(
                        Number::Angle,
                        10.0 * (one as f32 - 180.0),
                    ));
                    state.handle(Event::AdjustmentFinished);
                }
                5 => {
                    state.handle(Event::RatioChosen(Ratio::Free));
                }
                6 => {
                    state.handle(Event::QuarterTurned(other > 180.0));
                }
                7 => {
                    state.handle(Event::Undo);
                    state.handle(Event::Redo);
                }
                _ => {
                    // Without the protractor, the frame can be dragged.
                    state.handle(Event::StraighteningToggled);
                    let grip = [INSIDE, CORNER][dice(2) as usize];
                    drag(&mut state, grip, [one / 20.0 - 9.0, other / 20.0 - 9.0]);
                    state.handle(Event::StraighteningToggled);
                }
            }
            assert!(is_straightening(&state) && !view(&state)?.is_turning);
            let chain = state.editing().ok_or("no project")?.state().chain.clone();
            let placing = Placing::new(&chain, 1, &framing).ok_or("no compose edit")?;
            assert_ne!(placing.frame().size(), (0, 0));
        }
        work_off(&mut state)?;
        check_unreduced(&mut state)?;
        while can_undo(&state) {
            state.handle(Event::Undo);
        }
        assert_eq!(edits(&state)?, before);
    }
    Ok(())
}

/// Checks the newest picture and the frame in it, at full size in an area with room for all of it.
fn check_unreduced(state: &mut State) -> Tested {
    state.handle(Event::Room(300.0, 300.0));
    state.handle(Event::ZoomedTo(Level::Full));
    work_off(state)?;
    let (photo, view) = (shown_photo(state)?, view(state)?);
    let frame = view.frame.ok_or("no frame")?;
    assert!(frame.right() <= photo.full.0 as usize && frame.bottom() <= photo.full.1 as usize);
    check_shown(state, &edits(state)?, "at full size")
}
