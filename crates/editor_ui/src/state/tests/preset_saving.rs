//! Saving a preset made from the open project, and leaving meanwhile.

use super::presets::with_project;
use super::*;

/// The place `name`, where nothing is yet.
fn place(name: &str) -> ChosenPlace {
    ChosenPlace {
        path: name.into(),
        replaces: None,
    }
}

/// The preset that this action must save.
fn saving(action: Option<Action>) -> Result<NewPreset, String> {
    match action {
        Some(Action::SavePreset(_, preset)) => Ok(preset),
        other => Err(format!("{other:?}")),
    }
}

/// Goes through the dialog, and gives the preset that is saved then.
fn start(state: &mut State, id: PhotoId) -> Result<NewPreset, String> {
    let asked = state.handle(Event::PresetSaveAsked);
    if !matches!(&asked, Some(Action::ChoosePresetPlace(asked, project))
        if *asked == id && project == Path::new("a.cahun"))
    {
        return Err(format!("{asked:?}"));
    }
    let chosen = Some(place("presets/soft.toml"));
    saving(state.handle(Event::PresetPlaceChosen(id, chosen)))
}

fn failed() -> Event {
    Event::PresetSaved(Err(PresetSaveError::Failed("there is no room".to_owned())))
}

/// Saving the preset ends with the question about comments.
fn ask(state: &mut State) -> Option<Action> {
    state.handle(Event::PresetSaved(Err(PresetSaveError::LosesComments)))
}

/// Whether the project is to be saved.
fn is_save_due(actions: &[Action]) -> bool {
    actions.iter().any(|one| matches!(one, Action::Save(..)))
}

#[test]
fn test_save_preset_goes_through_the_dialog_and_changes_nothing_else()
-> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::MenuToggled(Menu::File));
    let before = state.editing().ok_or("no project")?.state().clone();
    assert!(state.can_save_preset());
    state.handle(Event::PresetSaveAsked);
    // One dialog at a time.
    assert!(state.menu().is_none() && !state.can_save_preset());
    assert!(state.handle(Event::PresetSaveAsked).is_none());
    assert!(state.handle(Event::PresetPlaceChosen(id, None)).is_none());
    assert!(state.can_save_preset());

    let preset = start(&mut state, id)?;
    assert_eq!((&preset.state, preset.may_lose_comments), (&before, false));
    assert_eq!(preset.place, place("presets/soft.toml"));
    assert!(!state.can_save_preset());
    assert!(state.handle(Event::PresetSaveAsked).is_none());
    assert!(due(&mut state).is_empty());
    assert!(state.handle(Event::PresetSaved(Ok(()))).is_none());
    // The list is read again. The last preset used stays, and the project has nothing to save or undo.
    let actions = due(&mut state);
    assert!(
        matches!(actions.as_slice(), [Action::ListPresets]),
        "{actions:?}"
    );
    let editing = state.editing().ok_or("no project")?;
    assert!(!editing.can_undo() && !editing.is_busy());
    assert_eq!(*editing.state(), before);
    assert!(state.error().is_none() && state.can_save_preset());
    Ok(())
}

#[test]
fn test_save_preset_needs_an_open_project() -> Result<(), Box<dyn StdError>> {
    let mut empty = State::new();
    assert!(!empty.can_save_preset());
    assert!(empty.handle(Event::PresetSaveAsked).is_none());
    let (mut raw, _) = with_photo()?;
    assert!(!raw.can_save_preset());
    assert!(raw.handle(Event::PresetSaveAsked).is_none());
    // Nor is there one any more if the project was closed while the dialog was open.
    let (mut state, id) = with_project()?;
    state.handle(Event::PresetSaveAsked);
    state.handle(Event::Close);
    let chosen = Event::PresetPlaceChosen(id, Some(place("a.toml")));
    assert!(state.handle(chosen).is_none());
    assert!(matches!(
        state.handle(Event::CloseWindow),
        Some(Action::Quit)
    ));
    Ok(())
}

#[test]
fn test_save_preset_takes_the_edits_as_they_are_when_the_place_is_chosen()
-> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::PresetSaveAsked);
    // Asking finishes the movement.
    assert!(is_save_due(&due(&mut state)));
    // The dialog does not keep the user from the window.
    state.handle(Event::NumberMoved(Number::Exposure, 6.0));
    let chosen = Event::PresetPlaceChosen(id, Some(place("a.toml")));
    let preset = saving(state.handle(chosen))?;
    assert_eq!(exposure(&state), Some(2.0));
    assert!(state.editing().is_some_and(|editing| !editing.is_moving()));
    let now = state.editing().ok_or("no project")?.state().clone();
    assert_eq!(preset.state, now);
    // What is changed later is not for the preset, even if the user has to answer first.
    state.handle(Event::NumberMoved(Number::Exposure, 9.0));
    state.handle(Event::AdjustmentFinished);
    ask(&mut state);
    let preset = saving(state.handle(Event::CommentsAnswered(true)))?;
    assert_eq!(preset.state, now);
    Ok(())
}

#[test]
fn test_save_preset_asks_before_comments_are_lost() -> Result<(), Box<dyn StdError>> {
    for (problem, is_certain) in [
        (PresetSaveError::LosesComments, true),
        (PresetSaveError::MayLoseComments, false),
    ] {
        for answer in [Event::CommentsAnswered(false), Event::Escaped] {
            let (mut state, id) = with_project()?;
            start(&mut state, id)?;
            let problem = Event::PresetSaved(Err(problem.clone()));
            assert!(state.handle(problem.clone()).is_none());
            let expected = CommentsQuestion {
                file: "soft.toml".to_owned(),
                is_certain,
            };
            assert_eq!(state.comments_question(), Some(expected));
            // Nothing else can be started or changed behind it.
            assert!(!state.can_save_preset() && !state.can_apply_preset() && !state.can_export());
            state.handle(Event::EditRemoved);
            assert!(state.editing().is_some_and(|editing| !editing.can_undo()));
            assert!(state.handle(answer).is_none());
            assert!(state.comments_question().is_none() && state.can_save_preset());
            assert!(state.error().is_none());
            assert!(state.handle(Event::CommentsAnswered(true)).is_none());

            start(&mut state, id)?;
            state.handle(problem);
            let preset = saving(state.handle(Event::CommentsAnswered(true)))?;
            assert!(preset.may_lose_comments);
            assert!(state.comments_question().is_none() && !state.can_save_preset());
            state.handle(Event::PresetSaved(Ok(())));
            assert!(state.can_save_preset());
        }
    }
    Ok(())
}

#[test]
fn test_failed_preset_says_why_and_keeps_the_photo_open() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    for leave in [
        None,
        Some(Event::Close),
        Some(Event::CloseWindow),
        Some(Event::QuitAsked),
    ] {
        start(&mut state, id)?;
        // The last error is over.
        assert!(state.error().is_none());
        let is_system = matches!(leave, Some(Event::QuitAsked));
        if let Some(leave) = leave {
            assert!(state.handle(leave).is_none());
        }
        let answer = state.handle(failed());
        assert_eq!(matches!(answer, Some(Action::AnswerQuit(false))), is_system);
        assert_eq!(answer.is_some(), is_system);
        let error = state.error().ok_or("no error")?;
        assert_eq!(
            (error.failure, error.file.as_str(), error.problem.as_str()),
            (Failure::SavingPreset, "soft.toml", "There is no room.")
        );
        assert_eq!(state.photo_name(), Some("a.cahun"));
        assert!(state.can_save_preset());
    }
    Ok(())
}

#[test]
fn test_leaving_waits_for_the_preset() -> Result<(), Box<dyn StdError>> {
    for leave in [Event::Close, Event::CloseWindow, Event::QuitAsked] {
        let (mut state, id) = with_project()?;
        start(&mut state, id)?;
        assert!(state.handle(leave.clone()).is_none());
        assert_eq!(state.photo_name(), Some("a.cahun"));
        let next = state.handle(Event::PresetSaved(Ok(())));
        match leave {
            Event::Close => assert!(next.is_none() && state.photo_name().is_none()),
            Event::CloseWindow => assert!(matches!(next, Some(Action::Quit))),
            _ => assert!(matches!(next, Some(Action::AnswerQuit(true)))),
        }
    }
    Ok(())
}

#[test]
fn test_leaving_waits_for_the_answer_about_comments() -> Result<(), Box<dyn StdError>> {
    for leave_first in [true, false] {
        for may_lose in [true, false] {
            let (mut state, id) = with_project()?;
            start(&mut state, id)?;
            // The system gets its answer at once, whichever comes first.
            let answer = if leave_first {
                assert!(state.handle(Event::QuitAsked).is_none());
                ask(&mut state)
            } else {
                assert!(ask(&mut state).is_none());
                state.handle(Event::QuitAsked)
            };
            assert!(matches!(answer, Some(Action::AnswerQuit(false))));
            assert!(state.comments_question().is_some());
            let next = state.handle(Event::CommentsAnswered(may_lose));
            if may_lose {
                saving(next)?;
                let end = state.handle(Event::PresetSaved(Ok(())));
                assert!(matches!(end, Some(Action::Quit)));
            } else {
                // The user goes on as before.
                assert!(next.is_none() && !state.is_leaving());
                assert!(state.can_save_preset());
            }
        }
    }
    Ok(())
}

#[test]
fn test_preset_outlives_a_photo_closed_without_saving() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    let chosen = start(&mut state, id)?;
    assert!(is_save_due(&due(&mut state)));
    state.handle(Event::Saved(id, Err(SaveError::Failed("no".to_owned()))));
    assert!(state.handle(Event::CloseWindow).is_none());
    ask(&mut state);
    // The project's question is above that about comments, and comes first.
    assert!(state.question().is_some() && state.comments_question().is_some());
    assert!(state.handle(Event::CloseWithoutSaving).is_none());
    assert!(state.photo_name().is_none() && state.comments_question().is_some());
    let preset = saving(state.handle(Event::CommentsAnswered(true)))?;
    assert_eq!(preset.state, chosen.state);
    let end = state.handle(Event::PresetSaved(Ok(())));
    assert!(matches!(end, Some(Action::Quit)));
    Ok(())
}
