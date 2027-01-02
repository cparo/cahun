//! Previews in the window: which are made and shown as controls move, and how much is kept for them.

use std::time::Duration;

use editor_core::Abandoned;
use editor_core::edit::EditKind;

use super::*;

/// A window of 6 x 6 physical pixels with the project `a.cahun` open, which has the tiny photo of 12 x 8.
fn with_project() -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(6.0, 6.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", PhotoState::starting(0.72))?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    assert!(reduce(&mut state)?.is_empty());
    state.handle(Event::WarningsDismissed);
    Ok((state, id))
}

/// The quick preview among these actions.
fn quick_in(actions: Vec<Action>) -> Option<(PhotoId, Ticket, QuickWork)> {
    actions.into_iter().find_map(|action| match action {
        Action::MakeQuick(id, ticket, work) => Some((id, ticket, work)),
        _ => None,
    })
}

/// Makes this quick preview, which takes as long as `time`, and gives what is due then.
fn make_quick(
    state: &mut State,
    (id, ticket, work): (PhotoId, Ticket, QuickWork),
    time: Duration,
) -> Result<Vec<Action>, Abandoned> {
    let done = work.run(&Workers::all())?;
    let ended = Instant::now() + time;
    state.handle(Event::QuickMade(id, ticket, Some(done), ended));
    Ok(due(state))
}

/// The exposure that this work shows, in steps.
fn steps(look: &Look) -> Option<f32> {
    look.chain.edits.iter().find_map(|edit| match &edit.kind {
        EditKind::Exposure(exposure) => Some((exposure.stops() * 3.0).round()),
        _ => None,
    })
}

#[test]
fn test_moving_control_shows_quick_previews() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let first = quick_in(due(&mut state)).ok_or("no quick preview")?;
    assert_eq!(first.2.selected, Step::Edit(0));
    assert_eq!(first.2.view.size, (6, 4));
    for steps in [2.0, 3.0] {
        state.handle(Event::NumberMoved(Number::Exposure, steps));
        assert!(due(&mut state).is_empty());
    }
    let next = make_quick(&mut state, first, Duration::from_millis(500))?;
    let next = quick_in(next).ok_or("no second quick preview")?;
    assert_eq!(steps(&next.2.look), Some(3.0));
    // That was slow, so it is half as wide and high, and drawn at the same size.
    assert!(next.2.is_half && next.2.kept.bytes() > 0);
    assert!(make_quick(&mut state, next, Duration::ZERO)?.is_empty());
    assert_eq!(shown(&state), Some([(3, 2), (6, 4)]));
    // Neither saved nor exact until it is let go.
    state.handle(Event::AdjustmentFinished);
    let actions = due(&mut state);
    assert!(
        matches!(
            actions.as_slice(),
            [Action::Save(..), Action::MakeExact(..)]
        ),
        "{actions:?}"
    );
    Ok(())
}

#[test]
fn test_late_previews_never_replace_a_newer_one() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    state.handle(Event::AdjustmentFinished);
    let Some(Action::MakeExact(_, late, work, _)) = due(&mut state).pop() else {
        return Err("no exact preview".into());
    };
    state.handle(Event::NumberMoved(Number::Exposure, 2.0));
    let quick = quick_in(due(&mut state)).ok_or("no quick preview")?;
    make_quick(&mut state, quick, Duration::ZERO)?;
    let before = shown(&state);
    // Neither its image nor its error counts any more, with the window at another size or not.
    for room in [6.0, 3.0] {
        state.handle(Event::Room(room, room));
        let image = finished(work.clone(), 12, 8);
        state.handle(Event::ExactMade(id, late, image));
        state.handle(Event::ExactMade(id, late, Err("abandoned".into())));
        assert!(state.warnings().is_empty());
    }
    state.handle(Event::Room(6.0, 6.0));
    assert_eq!(shown(&state), before);
    Ok(())
}

#[test]
fn test_quick_preview_of_a_closed_photo_is_dropped() -> Result<(), Box<dyn StdError>> {
    let (mut state, first) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let late = quick_in(due(&mut state)).ok_or("no quick preview")?;
    let second = open(&mut state, "b.raf")?;
    read(&mut state, second, raw_photo()?);
    due(&mut state);
    let next = state.handle(Event::Saved(first, Ok(None)));
    let (_, work) = developing(without_preset(&mut state, next))?;
    state.handle(Event::Developed(second, finished(work, 12, 8)));
    reduce(&mut state)?;
    // Its ticket can be the same as one of the other photo.
    state.handle(Event::Room(3.0, 3.0));
    let own = due(&mut state);
    assert!(make_quick(&mut state, late, Duration::ZERO)?.is_empty());
    assert!(reduce_with(&mut state, own)?.is_empty());
    assert_eq!(shown(&state), Some([(3, 2); 2]));
    Ok(())
}

#[test]
fn test_starting_a_project_and_saving_elsewhere_keep_the_preview() -> Result<(), Box<dyn StdError>>
{
    let mut state = State::new();
    state.handle(Event::Room(6.0, 6.0));
    let id = open(&mut state, "first.raf")?;
    let (_, work) = developing(read(&mut state, id, raw_photo()?))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    assert!(reduce(&mut state)?.is_empty());
    let before = shown(&state);
    state.handle(Event::StartProject);
    // The window changes size meanwhile.
    state.handle(Event::Room(3.0, 3.0));
    let late = due(&mut state);
    let project = Arc::new(NoProject("first.cahun"));
    state.handle(Event::Started(id, Ok(project)));
    remember(&mut state);
    assert!(due(&mut state).is_empty());
    assert!(before.is_some() && shown(&state).is_some());
    assert!(reduce_with(&mut state, late)?.is_empty());

    state.handle(Event::PlaceChosen(id, Some(place("b.cahun"))));
    assert!(matches!(due(&mut state).as_slice(), [Action::Save(..)]));
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let quick = quick_in(due(&mut state)).ok_or("no quick preview")?;
    let project: Arc<dyn Project> = Arc::new(NoProject("b.cahun"));
    state.handle(Event::Saved(id, Ok(Some(project))));
    assert!(make_quick(&mut state, quick, Duration::ZERO)?.is_empty());
    assert_eq!(shown(&state), Some([(3, 2); 2]));
    state.handle(Event::AdjustmentFinished);
    assert_eq!(state.photo_name(), Some("b.cahun"));
    assert!(matches!(
        due(&mut state).last(),
        Some(Action::MakeExact(..))
    ));
    Ok(())
}

#[test]
fn test_failed_quick_preview_changes_nothing() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let (id, ticket, _) = quick_in(due(&mut state)).ok_or("no quick preview")?;
    let before = shown(&state);
    state.handle(Event::QuickMade(id, ticket, None, Instant::now()));
    assert!(due(&mut state).is_empty());
    assert_eq!(shown(&state), before);
    state.handle(Event::NumberMoved(Number::Exposure, 2.0));
    assert!(quick_in(due(&mut state)).is_some());
    Ok(())
}

#[test]
fn test_everything_kept_for_a_long_chain_stays_within_the_limit() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let (_, _, mut work) = quick_in(due(&mut state)).ok_or("no quick preview")?;
    let mut edits = work.look.chain.edits.clone();
    while edits.len() < 40 {
        edits.extend(work.look.chain.edits.clone());
    }
    work.look.chain.edits = edits;
    work.selected = Step::Edit(39);
    let photo = state.photo.as_mut().ok_or("no photo")?;
    let developed = photo.developed.as_mut().ok_or("not developed")?;
    let all = QuickWork {
        room: developed.room_for_reduced(&photo.sensor, MAX_KEPT),
        ..work.clone()
    };
    let others = MAX_KEPT - all.room;
    let all = all.run(&Workers::all())?;
    // Everything fits for a photo as small as this, so a limit is tried that it does not fit in.
    let limit = others + 4000;
    let room = developed.room_for_reduced(&photo.sensor, limit);
    assert!(room > 0 && all.kept.bytes() > room);
    let some = QuickWork { room, ..work }.run(&Workers::all())?;
    assert_eq!(some.pictures, all.pictures);
    let sides = developed.previews.pictures();
    let pictures = sides.flat_map(|sides| sides.left.into_iter().chain([sides.right]));
    let pictures: usize = pictures.map(|picture| picture.bytes().len()).sum();
    let left = developed.left.as_ref().ok_or("no left side")?;
    let images = [
        photo.sensor.values().len() * 2,
        2 * 12 * 8 * 12,
        developed.finished.pixels().len() * 12,
        left.1.pixels().len() * 12,
        pictures,
        developed.steps.bytes(),
        some.kept.bytes(),
    ];
    assert!(images.iter().sum::<usize>() <= limit, "{images:?}");
    assert!(some.kept.bytes() > room / 2);
    Ok(())
}
