//! Zooming and moving around the photo in the window.

use editor_core::part::Part;

use super::*;
use crate::previews::View;

/// What is visible of the photo, and the corner of the photo on the screen.
fn seen(state: &State) -> Result<(View, (i64, i64)), String> {
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".to_owned());
    };
    let room = physical_room(state.room, state.scale);
    let view = photo.zoom.view(photo.full, room, None).ok_or("no room")?;
    Ok((view, photo.zoom.place(photo.full, room).corner))
}

#[test]
fn test_zooming_makes_one_picture_for_all_movements() -> Result<(), Box<dyn StdError>> {
    // 300 x 300 physical pixels, two for each logical one, and a photo of 600 x 400.
    let (mut state, _) = with_photo()?;
    assert_eq!(state.zoom_level(), Some(Level::Fit));
    state.handle(Event::MenuToggled(Menu::Zoom));
    state.handle(Event::ZoomedTo(Level::Full));
    assert!(state.menu().is_none());
    // Until the full-size picture is there, the small one is stretched.
    assert_eq!(shown(&state), Some([(300, 200), (600, 400)]));
    assert!(reduce(&mut state)?.is_empty());
    assert_eq!(shown(&state), Some([(600, 400); 2]));
    assert_eq!(seen(&state)?.1, (-150, -50));
    // A logical pixel of the pointer is two of the screen's, and a trackpad gives the screen's.
    state.handle(Event::PhotoDragged(10.0, -5.0));
    assert_eq!(seen(&state)?.1, (-130, -60));
    state.handle(Event::PhotoScrolled(10.0, 5.0));
    assert_eq!(seen(&state)?.1, (-120, -55));
    state.handle(Event::PhotoScrolled(1e6, -1e6));
    assert_eq!(seen(&state)?.1, (0, -100));
    for event in [
        Event::ZoomedTo(Level::Quadruple),
        Event::PhotoDragged(-500.0, 0.0),
        Event::ZoomedTo(Level::Double),
    ] {
        state.handle(event);
        assert!(due(&mut state).is_empty());
    }
    state.handle(Event::ZoomedTo(Level::Half));
    reduce(&mut state)?;
    assert_eq!(shown(&state), Some([(300, 200); 2]));
    Ok(())
}

#[test]
fn test_resized_window_keeps_a_valid_view() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_photo()?;
    state.handle(Event::ZoomedTo(Level::Full));
    reduce(&mut state)?;
    state.handle(Event::PhotoScrolled(-1e6, -1e6));
    assert_eq!(seen(&state)?.1, (-300, -100));
    // Wider than the photo, and lower. What was in the middle stays there as far as it can.
    state.handle(Event::Room(350.0, 100.0));
    assert!(due(&mut state).is_empty());
    let (view, corner) = seen(&state)?;
    assert_eq!(corner, (50, -150));
    let part = Part {
        left: 0,
        top: 150,
        width: 600,
        height: 200,
    };
    assert_eq!((view.size, view.part), ((600, 400), part));
    // On another screen, 100% still means its own pixels.
    state.handle(Event::Scale(1.0));
    assert!(due(&mut state).is_empty());
    assert_eq!(shown(&state), Some([(600, 400); 2]));
    Ok(())
}

#[test]
fn test_zoom_starts_afresh_with_each_photo_and_needs_one() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_photo()?;
    state.handle(Event::ZoomStepped(true));
    assert_ne!(state.zoom_level(), Some(Level::Fit));
    let id = open(&mut state, "second.raf")?;
    let (_, work) = developing(read(&mut state, id, sized(raw_photo()?, 60, 40)?))?;
    assert_eq!(state.zoom_level(), None);
    state.handle(Event::ZoomedTo(Level::Full));
    state.handle(Event::Developed(id, finished(work, 60, 40)));
    assert_eq!(state.zoom_level(), Some(Level::Fit));
    Ok(())
}

#[test]
fn test_moving_control_calculates_only_what_is_visible() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(6.0, 4.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", PhotoState::starting(0.72))?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    reduce(&mut state)?;
    state.handle(Event::ZoomedTo(Level::Full));
    state.handle(Event::PhotoScrolled(1e6, 1e6));
    reduce(&mut state)?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let mut actions = due(&mut state);
    let Some(Action::MakeQuick(_, ticket, work)) = actions.pop() else {
        return Err("no quick preview".into());
    };
    let part = Part::whole((6, 4));
    assert_eq!((work.view.size, work.view.part), ((12, 8), part));
    // The line of the wipe is in the middle, and each side is made only where it is seen.
    let left = Part { width: 3, ..part };
    let right = Part { left: 3, ..left };
    assert_eq!((work.view.left, work.view.right), (Some(left), right));
    // The photo moves while it is being made.
    state.handle(Event::PhotoScrolled(-2.0, 0.0));
    let done = work.run(&Workers::all())?;
    state.handle(Event::QuickMade(id, ticket, Some(done), Instant::now()));
    let Content::Photo(photo) = state.content() else {
        return Err("no photo".into());
    };
    // It says which part it has, and the exact picture of everything is under it.
    let parts: Vec<Part> = photo.pictures.iter().map(|one| one.right.part()).collect();
    assert_eq!(parts, [Part::whole((12, 8)), right]);
    assert!(
        photo
            .pictures
            .iter()
            .all(|one| one.right.photo() == (12, 8))
    );
    let next = due(&mut state);
    let [Action::MakeQuick(_, _, work)] = next.as_slice() else {
        return Err(format!("{next:?}").into());
    };
    assert_eq!(work.view.part, Part { left: 2, ..part });
    Ok(())
}
