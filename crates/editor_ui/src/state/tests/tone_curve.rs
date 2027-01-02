//! The controls of a tone curve in the window, and the histogram behind it.

use editor_core::tone_curve::ToneCurve;

use super::*;
use crate::curve_pointer::place;

/// A window with this state in a project, developed, with the edit of this number selected.
fn with_state(start: PhotoState, edit: usize) -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(6.0, 6.0));
    state.handle(Event::StripRoom(1000.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", start)?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    assert!(reduce(&mut state)?.is_empty());
    select(&mut state, edit);
    Ok((state, id))
}

/// Selects the edit of this number in the strip.
fn select(state: &mut State, edit: usize) {
    state.handle(Event::StripPressed((edit + 1) as f32 * 144.0 + 76.0));
    state.handle(Event::StripReleased(None));
}

fn curve(state: &State) -> Result<ToneCurve, &'static str> {
    let curve = state.editing().and_then(Editing::curve);
    curve.cloned().ok_or("no curve")
}

fn selected_point(state: &State) -> Option<usize> {
    state.editing().and_then(Editing::point)
}

/// Presses the pointer on this point of the curve.
fn press(state: &mut State, point: usize) -> Result<(f32, f32), Box<dyn StdError>> {
    let at = place(curve(state)?.points()[point].at);
    state.handle(Event::CurvePressed(at));
    assert_eq!(selected_point(state), Some(point));
    Ok(at)
}

#[test]
fn test_dragging_a_point_changes_the_curve_until_it_is_let_go() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_state(PhotoState::starting(0.72), 1)?;
    let before = curve(&state)?;
    let (x, y) = press(&mut state, 1)?;
    state.handle(Event::CurveDragged((x, y - 34.0)));
    // A key that is let go in the middle of it ends nothing.
    state.handle(Event::AdjustmentFinished);
    assert!(state.editing().is_some_and(Editing::is_moving));
    // The last movement may come only with the release.
    state.handle(Event::CurveReleased(Some((x, y - 17.0))));
    assert!(!state.editing().is_some_and(Editing::is_moving));
    assert_eq!(curve(&state)?.points()[1].at.output, -4.45);
    state.handle(Event::Undo);
    assert_eq!(curve(&state)?, before);
    Ok(())
}

#[test]
fn test_escape_gives_back_the_curve_then_the_typing_then_the_selection()
-> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_state(PhotoState::starting(0.72), 1)?;
    let before = curve(&state)?;
    let (x, y) = press(&mut state, 1)?;
    state.handle(Event::CurveDragged((x, y - 34.0)));
    assert_ne!(curve(&state)?, before);
    state.handle(Event::Escaped);
    state.handle(Event::CurveReleased(None));
    assert_eq!((curve(&state)?, selected_point(&state)), (before, Some(1)));
    state.handle(Event::NumberTyped(Number::PointInput, "x".to_owned()));
    state.handle(Event::Escaped);
    assert_eq!(selected_point(&state), Some(1));
    state.handle(Event::Escaped);
    assert_eq!(selected_point(&state), None);
    Ok(())
}

#[test]
fn test_deleted_takes_the_point_and_then_the_edit() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_state(PhotoState::starting(0.72), 1)?;
    press(&mut state, 1)?;
    state.handle(Event::CurveReleased(None));
    state.handle(Event::Deleted);
    assert_eq!(curve(&state)?.points().len(), 3);
    // A press beside the curve selects nothing.
    state.handle(Event::CurvePressed((20.0, 20.0)));
    state.handle(Event::CurveReleased(None));
    assert_eq!(
        (curve(&state)?.points().len(), selected_point(&state)),
        (3, None)
    );
    state.handle(Event::Deleted);
    assert!(curve(&state).is_err());
    Ok(())
}

#[test]
fn test_histogram_is_that_of_the_image_reaching_the_selected_curve() -> Result<(), Box<dyn StdError>>
{
    let mut start = PhotoState::starting(0.72);
    start.chain.edits.push(start.chain.edits[1].clone());
    let (mut state, id) = with_state(start, 0)?;
    // An edit that is no curve has none.
    assert!(state.histogram().is_none());
    select(&mut state, 1);
    let first = state.histogram().cloned().ok_or("no histogram")?;
    select(&mut state, 2);
    let second = state.histogram().cloned().ok_or("no histogram")?;
    assert_ne!(first, second);
    let count = |histogram: &Histogram| {
        histogram.bins().iter().sum::<u32>() + histogram.below() + histogram.above()
    };
    assert_eq!(count(&first), count(&second));
    // Dragging and its quick previews do not change it. The next exact preview does.
    select(&mut state, 1);
    let (x, y) = press(&mut state, 1)?;
    state.handle(Event::CurveDragged((x, y - 34.0)));
    let moving = due(&mut state);
    assert!(matches!(moving[..], [Action::MakeQuick(..)]), "{moving:?}");
    state.handle(Event::CurveReleased(None));
    select(&mut state, 2);
    assert_eq!(state.histogram(), Some(&second));
    let exact = due(&mut state).into_iter().find_map(|action| match action {
        Action::MakeExact(_, ticket, work, _) => Some((ticket, work)),
        _ => None,
    });
    let (ticket, work) = exact.ok_or("no exact preview")?;
    let made = finished(work, 12, 8);
    state.handle(Event::ExactMade(id, ticket, made));
    let after = state.histogram().ok_or("no histogram")?;
    assert!(*after != second && count(after) == count(&second));
    Ok(())
}
