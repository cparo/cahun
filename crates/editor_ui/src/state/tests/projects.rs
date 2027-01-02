//! Starting, changing, saving and leaving a project in the window.

use super::*;
use crate::editing::tests::framing;

/// Lets the exposure go at this number of steps, and gives the work that follows.
pub(super) fn adjust(state: &mut State, steps: f32) -> Vec<Action> {
    assert!(
        state
            .handle(Event::NumberMoved(Number::Exposure, steps))
            .is_none()
    );
    assert!(state.handle(Event::AdjustmentFinished).is_none());
    due(state)
}

/// The save among these actions. There must be at most one.
pub(super) fn save_in(actions: Vec<Action>) -> Option<Save> {
    let mut saves = actions.into_iter().filter_map(|action| match action {
        Action::Save(_, save) => Some(save),
        _ => None,
    });
    let save = saves.next();
    assert!(saves.next().is_none());
    save
}

/// The exposure in this state, in steps.
pub(super) fn steps(state: &PhotoState) -> Option<f32> {
    let editing = Editing::new(
        Arc::new(NoProject("")),
        state.clone(),
        None,
        framing(),
        Step::Edit(0),
    );
    editing.value(Number::Exposure).map(|stops| stops * 3.0)
}

/// A window with the project `a.cahun` open and developed.
pub(super) fn with_project() -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(300.0, 300.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", PhotoState::starting(0.72))?;
    let photo = sized(photo, 600, 400)?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 600, 400)));
    assert!(reduce(&mut state)?.is_empty());
    state.handle(Event::WarningsDismissed);
    Ok((state, id))
}

/// The same with a change whose save failed because of this.
pub(super) fn with_failed_save(problem: SaveError) -> Result<(State, PhotoId), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    save_in(adjust(&mut state, 1.0)).ok_or("no save")?;
    assert!(state.handle(Event::Saved(id, Err(problem))).is_none());
    assert!(due(&mut state).is_empty());
    Ok((state, id))
}

pub(super) fn no_room() -> SaveError {
    SaveError::Failed("there is no room".to_owned())
}

#[test]
fn test_raw_file_offers_a_project_and_no_controls() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    let panel = state.opening_panel().ok_or("no panel")?;
    assert_eq!((panel.project, panel.can_start), (None, true));
    assert!(state.editing().is_none());
    assert!(adjust(&mut state, 3.0).is_empty());

    let started = state.handle(Event::StartProject);
    let Some(Action::Start(_, _, start, None)) = started else {
        return Err(format!("{started:?}").into());
    };
    assert_eq!(start, PhotoState::starting(0.72));
    assert!(state.opening_panel().is_some_and(|panel| !panel.can_start));
    // A second press does nothing more.
    assert!(state.handle(Event::StartProject).is_none());
    let project = Arc::new(NoProject("photos/first-2.cahun"));
    assert!(state.handle(Event::Started(id, Ok(project))).is_none());
    assert!(state.opening_panel().is_none());
    assert_eq!(state.photo_name(), Some("first-2.cahun"));
    remember(&mut state);
    // It was just saved, and the photo is as it was.
    assert!(due(&mut state).is_empty());
    assert!(shown(&state).is_some());
    assert!(save_in(adjust(&mut state, 3.0)).is_some());
    Ok(())
}

#[test]
fn test_opening_panel_names_an_existing_project() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open(&mut state, "a.raf")?;
    let source = Source::Raw {
        raw: Arc::new(NoRaw),
        project: Some("a.cahun".into()),
    };
    let sensor = sensor()?;
    state.handle(Event::Read(id, Ok(Opened { sensor, source })));
    let panel = state.opening_panel().ok_or("no panel")?;
    assert_eq!(panel.project, Some("a.cahun".into()));
    Ok(())
}

#[test]
fn test_start_asks_for_a_place_if_the_folder_takes_no_project() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    state.handle(Event::StartProject);
    let refused = || Err(StartError::Place("read only".to_owned()));
    let action = state.handle(Event::Started(id, refused()));
    assert!(
        matches!(&action, Some(Action::ChoosePlace(_, place)) if place == Path::new("photos/first.cahun")),
        "{action:?}"
    );
    let problem = state.opening_panel().and_then(|panel| panel.problem);
    assert_eq!(problem.as_deref(), Some("Read only."));
    // Choosing none starts none.
    assert!(state.handle(Event::PlaceChosen(id, None)).is_none());
    state.handle(Event::StartProject);
    state.handle(Event::Started(id, refused()));
    let action = state.handle(Event::PlaceChosen(id, Some(place("b.cahun"))));
    assert!(
        matches!(&action, Some(Action::Start(_, _, _, Some(chosen))) if *chosen == place("b.cahun")),
        "{action:?}"
    );
    state.handle(Event::Started(id, Err(StartError::Other("damaged".into()))));
    assert!(
        state
            .error()
            .is_some_and(|error| error.failure == Failure::Starting)
    );
    assert!(state.opening_panel().is_some() && shown(&state).is_some());
    Ok(())
}

#[test]
fn test_opening_a_project_writes_nothing() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::Room(200.0, 200.0));
    assert!(reduce(&mut state)?.is_empty());
    for event in [
        Event::Save,
        Event::AdjustmentFinished,
        Event::NumberEntered,
        Event::NumberMoved(Number::Exposure, 0.0),
        Event::AdjustmentFinished,
    ] {
        state.handle(event);
        assert!(due(&mut state).is_empty());
    }
    let answer = state.handle(Event::QuitAsked);
    assert!(matches!(answer, Some(Action::AnswerQuit(true))));
    Ok(())
}

#[test]
fn test_finished_adjustment_is_saved_and_drawn() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let mut actions = adjust(&mut state, 2.0);
    let Some(Action::MakeExact(_, ticket, work, _)) = actions.pop() else {
        return Err("not drawn".into());
    };
    let save = save_in(actions).ok_or("not saved")?;
    assert_eq!(save.state.chain, work.look.chain);
    assert_eq!(steps(&save.state), Some(2.0));
    // The last picture stays until the next is ready.
    assert_eq!(shown(&state), Some([(300, 200); 2]));
    let finished = finished(work, 600, 400)?;
    let picture = finished.picture.clone().ok_or("no picture")?;
    state.handle(Event::ExactMade(id, ticket, Ok(finished)));
    assert!(due(&mut state).is_empty());
    assert!(
        matches!(state.content(), Content::Photo(shown) if Arc::ptr_eq(&shown.pictures[0].right, &picture))
    );
    // What the sensor stage warns about was said when the photo was opened.
    assert!(state.warnings().is_empty());
    Ok(())
}

#[test]
fn test_adjustment_before_the_photo_is_developed_is_drawn_after() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", PhotoState::starting(0.72))?;
    let photo = sized(photo, 60, 40)?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    let actions = adjust(&mut state, 1.0);
    assert!(matches!(actions.as_slice(), [Action::Save(..)]));
    state.handle(Event::Developed(id, finished(work, 60, 40)));
    assert!(matches!(
        due(&mut state).as_slice(),
        [Action::MakeExact(..)]
    ));
    Ok(())
}

#[test]
fn test_changes_during_a_save_go_into_the_next() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    assert!(save_in(adjust(&mut state, 1.0)).is_some());
    assert!(save_in(adjust(&mut state, 2.0)).is_none());
    assert!(save_in(adjust(&mut state, 3.0)).is_none());
    // Closing waits for both.
    assert!(state.handle(Event::Close).is_none());
    assert!(state.is_waiting_for_save());
    assert!(state.handle(Event::Saved(id, Ok(None))).is_none());
    assert_eq!(state.photo_name(), Some("a.cahun"));
    let save = save_in(due(&mut state)).ok_or("no second save")?;
    assert_eq!(steps(&save.state), Some(3.0));
    assert!(state.handle(Event::Saved(id, Ok(None))).is_none());
    assert!(matches!(state.content(), Content::Empty));
    Ok(())
}

#[test]
fn test_quitting_waits_for_the_last_save() -> Result<(), Box<dyn StdError>> {
    for (asks, is_system) in [
        (vec![Event::QuitAsked], true),
        (vec![Event::CloseWindow], false),
        (vec![Event::CloseWindow, Event::CloseWindow], false),
        (vec![Event::QuitAsked, Event::CloseWindow], true),
        (vec![Event::CloseWindow, Event::QuitAsked], true),
    ] {
        let (mut state, id) = with_project()?;
        // Neither let go nor saved yet.
        state.handle(Event::NumberMoved(Number::Exposure, 4.0));
        let mut save = None;
        for ask in asks {
            assert!(state.handle(ask).is_none());
            save = save.or(save_in(due(&mut state)));
        }
        let save = save.ok_or("no save")?;
        assert_eq!(steps(&save.state), Some(4.0));
        // Nothing else gives the answer.
        assert!(!matches!(
            state.handle(Event::Scale(2.0)),
            Some(Action::Quit | Action::AnswerQuit(_))
        ));
        match state.handle(Event::Saved(id, Ok(None))) {
            Some(Action::AnswerQuit(true)) => assert!(is_system),
            Some(Action::Quit) => assert!(!is_system),
            other => return Err(format!("{other:?}").into()),
        }
    }
    Ok(())
}

#[test]
fn test_quitting_keeps_a_value_that_was_typed() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberTyped(Number::Exposure, "1".to_owned()));
    assert!(due(&mut state).is_empty());
    assert!(state.handle(Event::QuitAsked).is_none());
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert_eq!(steps(&save.state), Some(3.0));
    // One that is not allowed holds nothing up.
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberTyped(Number::Exposure, "9".to_owned()));
    let answer = state.handle(Event::QuitAsked);
    assert!(matches!(answer, Some(Action::AnswerQuit(true))));
    Ok(())
}

#[test]
fn test_quitting_waits_for_a_project_being_started() -> Result<(), Box<dyn StdError>> {
    for result in [
        Ok(Arc::new(NoProject("first.cahun")) as Arc<dyn Project>),
        Err(StartError::Place("read only".to_owned())),
    ] {
        let (mut state, id) = with_photo()?;
        state.handle(Event::StartProject);
        assert!(state.handle(Event::QuitAsked).is_none());
        let is_started = result.is_ok();
        let mut answer = state.handle(Event::Started(id, result));
        if is_started {
            // The project has used the choice of no preset.
            assert!(answer.is_none());
            answer = remember(&mut state);
        }
        assert!(matches!(answer, Some(Action::AnswerQuit(true))));
    }
    Ok(())
}

#[test]
fn test_save_that_ends_does_not_quit_unasked() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    adjust(&mut state, 1.0);
    assert!(state.handle(Event::Saved(id, Ok(None))).is_none());
    assert!(state.save_warning().is_none());
    Ok(())
}

#[test]
fn test_failed_save_warns_until_one_succeeds() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_failed_save(no_room())?;
    let warning = state.save_warning().ok_or("no warning")?;
    assert!(warning.contains("there is no room"), "{warning}");
    assert!(state.question().is_none());
    state.handle(Event::WarningsDismissed);
    assert!(state.save_warning().is_some());
    // Editing goes on, and each change tries again.
    assert!(save_in(adjust(&mut state, 2.0)).is_some());
    state.handle(Event::Saved(id, Err(no_room())));
    state.handle(Event::Save);
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert_eq!(steps(&save.state), Some(2.0));
    state.handle(Event::Saved(id, Ok(None)));
    assert!(state.save_warning().is_none());
    Ok(())
}

#[test]
fn test_leaving_after_a_failed_save_asks_first() -> Result<(), Box<dyn StdError>> {
    for (leave, is_system) in [
        (Event::Close, false),
        (Event::CloseWindow, false),
        (Event::QuitAsked, true),
    ] {
        let (mut state, _) = with_failed_save(no_room())?;
        let answer = state.handle(leave.clone());
        // The system is not kept waiting for the user.
        assert_eq!(matches!(answer, Some(Action::AnswerQuit(false))), is_system);
        assert_eq!(answer.is_some(), is_system);
        let question = state.question().ok_or("no question")?;
        assert_eq!(question.problem, "There is no room.");
        assert!(question.is_leaving && question.save_anyway.is_none());
        // Cancelling goes back to editing.
        state.handle(Event::QuestionCancelled);
        assert!(state.question().is_none() && state.save_warning().is_some());
        assert_eq!(state.photo_name(), Some("a.cahun"));
        assert!(state.handle(Event::Scale(1.0)).is_none());

        state.handle(leave.clone());
        let after = state.handle(Event::CloseWithoutSaving);
        assert!(state.photo_name().is_none() && due(&mut state).is_empty());
        let quits = matches!(after, Some(Action::Quit));
        assert_eq!(quits, !matches!(leave, Event::Close), "{after:?}");
    }
    Ok(())
}

#[test]
fn test_saving_elsewhere_goes_on_with_leaving() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_failed_save(no_room())?;
    state.handle(Event::CloseWindow);
    let action = state.handle(Event::SaveElsewhere);
    assert!(
        matches!(&action, Some(Action::ChoosePlace(_, place)) if place == Path::new("a.cahun"))
    );
    // Without a place, the question stays.
    assert!(state.handle(Event::PlaceChosen(id, None)).is_none());
    assert!(state.question().is_some());
    state.handle(Event::SaveElsewhere);
    let next = state.handle(Event::PlaceChosen(id, Some(place("b.cahun"))));
    assert!(next.is_none() && state.question().is_none());
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert_eq!(save.place, Some(place("b.cahun")));
    let project = Arc::new(NoProject("b.cahun"));
    let next = state.handle(Event::Saved(id, Ok(Some(project))));
    assert!(matches!(next, Some(Action::Quit)));
    assert_eq!(state.photo_name(), Some("b.cahun"));
    Ok(())
}

#[test]
fn test_somebody_else_s_change_is_not_replaced_without_asking() -> Result<(), Box<dyn StdError>> {
    for (problem, words) in [
        (SaveError::Changed, "Replace It"),
        (SaveError::Gone, "Create It Again"),
    ] {
        let (mut state, id) = with_failed_save(problem.clone())?;
        let question = state.question().ok_or("no question")?;
        assert_eq!(question.save_anyway, Some(words));
        assert!(!question.is_leaving);
        // There is nothing to close, so this does nothing.
        state.handle(Event::CloseWithoutSaving);
        assert!(state.photo_name().is_some());
        // Putting it off keeps the warning. The next change asks again.
        state.handle(Event::Escaped);
        assert!(state.question().is_none() && state.save_warning().is_some());
        state.handle(Event::SaveAnyway);
        assert!(due(&mut state).is_empty());
        let save = save_in(adjust(&mut state, 2.0)).ok_or("no save")?;
        assert!(!save.may_replace);
        state.handle(Event::Saved(id, Err(problem)));
        assert!(state.question().is_some());
        state.handle(Event::SaveAnyway);
        assert!(save_in(due(&mut state)).is_some_and(|save| save.may_replace));
        state.handle(Event::Saved(id, Ok(None)));
        assert!(state.question().is_none() && state.save_warning().is_none());
    }
    Ok(())
}

#[test]
fn test_opening_another_photo_waits_for_the_last_save() -> Result<(), Box<dyn StdError>> {
    let (mut state, first) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 1.0));
    let second = open(&mut state, "b.raf")?;
    assert!(read(&mut state, second, raw_photo()?).is_none());
    assert!(save_in(due(&mut state)).is_some());
    assert_eq!(state.photo_name(), Some("a.cahun"));
    let next = state.handle(Event::Saved(first, Ok(None)));
    let next = without_preset(&mut state, next);
    assert!(matches!(next, Some(Action::Develop(id, ..)) if id == second));
    assert_eq!(state.photo_name(), Some("b.raf"));
    Ok(())
}

#[test]
fn test_opening_another_photo_asks_after_a_failed_save() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_failed_save(no_room())?;
    let second = open(&mut state, "b.raf")?;
    assert!(state.question().is_none());
    // One that cannot be opened changes nothing.
    state.handle(Event::Read(second, Err("damaged".into())));
    assert!(state.question().is_none() && state.editing().is_some());
    for is_cancelled in [true, false] {
        let second = open(&mut state, "b.raf")?;
        assert!(read(&mut state, second, raw_photo()?).is_none());
        assert!(state.question().is_some_and(|question| question.is_leaving));
        if is_cancelled {
            state.handle(Event::QuestionCancelled);
            assert_eq!(state.photo_name(), Some("a.cahun"));
        } else {
            let next = state.handle(Event::CloseWithoutSaving);
            let next = without_preset(&mut state, next);
            assert!(matches!(next, Some(Action::Develop(id, ..)) if id == second));
            assert_eq!(state.photo_name(), Some("b.raf"));
        }
    }
    Ok(())
}

#[test]
fn test_project_read_before_the_last_save_is_read_again() -> Result<(), Box<dyn StdError>> {
    let (mut state, first) = with_project()?;
    adjust(&mut state, 1.0);
    // The project that is open, as it was before the save.
    let again = open(&mut state, "a.cahun")?;
    let old = || project_photo("a.cahun", PhotoState::starting(0.72));
    assert!(state.handle(Event::Read(again, Ok(old()?))).is_none());
    let next = state.handle(Event::Saved(first, Ok(None)));
    assert!(matches!(next, Some(Action::Read(id, _)) if id == again));
    let next = state.handle(Event::Read(again, Ok(old()?)));
    assert!(matches!(next, Some(Action::Develop(id, ..)) if id == again));
    Ok(())
}

#[test]
fn test_photo_that_cannot_be_drawn_again_stays_open() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let Some(Action::MakeExact(_, ticket, ..)) = adjust(&mut state, 1.0).pop() else {
        return Err("not drawn".into());
    };
    let failed = Err("something went wrong".into());
    state.handle(Event::ExactMade(id, ticket, failed));
    assert!(save_in(due(&mut state)).is_none());
    assert_eq!(state.warnings().len(), 1);
    assert!(shown(&state).is_some() && state.editing().is_some());
    Ok(())
}

#[test]
fn test_chain_without_exposure_has_no_control_and_no_error() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open(&mut state, "a.cahun")?;
    let photo = project_photo("a.cahun", PhotoState::default())?;
    state.handle(Event::Read(id, Ok(photo)));
    assert_eq!(exposure(&state), None);
    assert!(adjust(&mut state, 1.0).is_empty());
    assert!(state.error().is_none() && state.warnings().is_empty());
    Ok(())
}
