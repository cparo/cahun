//! Exporting from the window, and leaving meanwhile.

use editor_core::export::ExportSettings;

use super::*;

/// A window with the project `photos/a.cahun` open and developed.
fn with_project() -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(300.0, 300.0));
    let id = open(&mut state, "photos/a.cahun")?;
    let photo = project_photo("photos/a.cahun", PhotoState::starting(0.72))?;
    let photo = sized(photo, 600, 400)?;
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 600, 400)));
    assert!(reduce(&mut state)?.is_empty());
    Ok((state, id))
}

/// The place `name`, where nothing is yet.
fn place(name: &str) -> ChosenPlace {
    ChosenPlace {
        path: name.into(),
        replaces: None,
    }
}

/// Goes through the panel and the dialog, and gives the export that starts.
fn start(state: &mut State, id: PhotoId) -> Result<Export, String> {
    state.handle(Event::ExportAsked);
    let asked = state.handle(Event::ExportPlaceAsked);
    if !matches!(asked, Some(Action::ChooseExport(asked, ..)) if asked == id) {
        return Err(format!("{asked:?}"));
    }
    let chosen = Event::ExportPlaceChosen(id, Some(place("out/a-export.jpg")));
    match state.handle(chosen) {
        Some(Action::Export(started, _, export)) if started == id => Ok(export),
        other => Err(format!("{other:?}")),
    }
}

/// The save among the work that is due, if any.
fn save(state: &mut State) -> Option<Save> {
    due(state).into_iter().find_map(|action| match action {
        Action::Save(_, save) => Some(save),
        _ => None,
    })
}

fn sign(state: &State) -> Option<&'static str> {
    state.export_sign().map(|(words, _)| words)
}

#[test]
fn test_export_goes_through_the_panel_and_the_dialog() -> Result<(), Box<dyn StdError>> {
    for (mut state, id, path) in [
        with_photo().map(|(state, id)| (state, id, "photos/first.raf"))?,
        with_project().map(|(state, id)| (state, id, "photos/a.cahun"))?,
    ] {
        state.handle(Event::MenuToggled(Menu::File));
        assert!(state.can_export() && state.export_panel().is_none());
        assert!(state.handle(Event::ExportAsked).is_none());
        assert!(state.menu().is_none());
        let panel = state.export_panel().ok_or("no panel")?;
        assert_eq!(*panel.settings(), ExportSettings::default());
        state.handle(Event::FormatChosen(ExportFormat::Tiff));
        let action = state.handle(Event::ExportPlaceAsked);
        assert!(
            matches!(&action, Some(Action::ChooseExport(asked, photo, ExportFormat::Tiff))
                if *asked == id && photo == Path::new(path)),
            "{action:?}"
        );
        // A second dialog would cover the first.
        assert!(state.handle(Event::ExportPlaceAsked).is_none());
        // Choosing no place goes back to the panel.
        assert!(state.handle(Event::ExportPlaceChosen(id, None)).is_none());
        assert!(state.export_panel().is_some() && sign(&state).is_none());
        let export = start(&mut state, id)?;
        assert_eq!(export.place, place("out/a-export.jpg"));
        assert_eq!(export.state.export.format, ExportFormat::Tiff);
        assert!(state.export_panel().is_none());
        assert_eq!(sign(&state), Some("Exporting the photo…"));
        // One at a time.
        assert!(!state.can_export());
        state.handle(Event::ExportAsked);
        assert!(state.export_panel().is_none());
        assert!(state.handle(Event::Exported(id, Ok(()))).is_none());
        assert!(sign(&state).is_none() && state.error().is_none() && state.can_export());
    }
    Ok(())
}

#[test]
fn test_export_of_a_raw_file_saves_no_project() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    state.handle(Event::ExportAsked);
    state.handle(Event::NumberMoved(Number::JpegQuality, 80.0));
    state.handle(Event::AdjustmentFinished);
    assert!(due(&mut state).is_empty());
    let export = start(&mut state, id)?;
    assert_eq!(export.state.export.jpeg.quality.get(), 80);
    state.handle(Event::Exported(id, Ok(())));
    remember(&mut state);
    assert!(due(&mut state).is_empty());
    assert!(state.opening_panel().is_some());
    // A project that is started now keeps the settings.
    let Some(Action::Start(_, _, start, None)) = state.handle(Event::StartProject) else {
        return Err("not started".into());
    };
    assert_eq!(start.export, export.state.export);
    assert!(!state.can_export());
    Ok(())
}

#[test]
fn test_export_settings_are_saved_and_last_until_the_photo_closes() -> Result<(), Box<dyn StdError>>
{
    let (mut state, id) = with_project()?;
    state.handle(Event::ExportAsked);
    assert!(due(&mut state).is_empty());
    for place in [90.0, 60.0] {
        state.handle(Event::NumberMoved(Number::JpegQuality, place));
        assert!(due(&mut state).is_empty());
    }
    state.handle(Event::AdjustmentFinished);
    let saved = save(&mut state).ok_or("not saved")?.state.export;
    assert_eq!(saved.jpeg.quality.get(), 60);
    state.handle(Event::Saved(id, Ok(None)));
    state.handle(Event::SubsamplingChosen(ChromaSubsampling::Ratio422));
    state.handle(Event::NumberTyped(Number::JpegQuality, "70".to_owned()));
    // Closing the panel takes what was typed.
    state.handle(Event::ExportPanelClosed);
    let saved = save(&mut state).ok_or("not saved")?.state.export;
    assert_eq!(saved.jpeg.quality.get(), 70);
    assert_eq!(saved.jpeg.chroma_subsampling, ChromaSubsampling::Ratio422);
    state.handle(Event::Saved(id, Ok(None)));
    assert!(!state.editing().ok_or("no project")?.can_undo());
    // Nothing is drawn again.
    assert!(due(&mut state).is_empty());
    state.handle(Event::ExportAsked);
    let panel = state.export_panel().ok_or("no panel")?;
    assert_eq!(*panel.settings(), saved);
    // The next photo has its own.
    let next = open(&mut state, "b.raf")?;
    let (_, work) = developing(read(&mut state, next, sized(raw_photo()?, 60, 40)?))?;
    assert!(state.export_panel().is_none());
    state.handle(Event::Developed(next, finished(work, 60, 40)));
    state.handle(Event::ExportAsked);
    let panel = state.export_panel().ok_or("no panel")?;
    assert_eq!(*panel.settings(), ExportSettings::default());
    Ok(())
}

#[test]
fn test_export_waits_for_a_quality_that_is_allowed() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::ExportAsked);
    state.handle(Event::NumberTyped(Number::JpegQuality, "0".to_owned()));
    assert!(state.handle(Event::ExportPlaceAsked).is_none());
    assert!(
        state
            .export_panel()
            .is_some_and(|panel| panel.problem().is_some())
    );
    // Escape first drops it, and then closes the panel.
    state.handle(Event::Escaped);
    assert_eq!(
        state.export_panel().map(ExportPanel::text).as_deref(),
        Some("95")
    );
    state.handle(Event::Escaped);
    assert!(state.export_panel().is_none());
    // Without Return, what was typed counts all the same.
    state.handle(Event::ExportAsked);
    state.handle(Event::NumberTyped(Number::JpegQuality, "50".to_owned()));
    assert_eq!(start(&mut state, id)?.state.export.jpeg.quality.get(), 50);
    Ok(())
}

#[test]
fn test_shortcuts_change_no_edit_behind_the_export_panel() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    // Asking for the panel finishes the movement.
    state.handle(Event::ExportAsked);
    assert!(save(&mut state).is_some());
    for event in [Event::Undo, Event::Deleted, Event::EditRemoved] {
        state.handle(event);
        assert_eq!(exposure(&state), Some(1.0));
    }
    state.handle(Event::NumberTyped(Number::JpegQuality, "5".to_owned()));
    state.handle(Event::UndoTyping);
    assert_eq!(
        state.export_panel().map(ExportPanel::text).as_deref(),
        Some("95")
    );
    state.handle(Event::ExportPanelClosed);
    state.handle(Event::Undo);
    assert_eq!(exposure(&state), Some(0.0));
    Ok(())
}

#[test]
fn test_edit_made_during_an_export_does_not_change_it() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let export = start(&mut state, id)?;
    let before = export.clone();
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::AdjustmentFinished);
    assert_eq!(exposure(&state), Some(1.0));
    assert!(save(&mut state).is_some());
    assert_eq!(export.state, before.state);
    assert_eq!(export.state, PhotoState::starting(0.72));
    assert!(!export.workers.is_abandoned());
    Ok(())
}

#[test]
fn test_leaving_waits_for_the_export() -> Result<(), Box<dyn StdError>> {
    for is_cancelled in [false, true] {
        for leave in [Event::Close, Event::CloseWindow, Event::QuitAsked] {
            let (mut state, id) = with_photo()?;
            let export = start(&mut state, id)?;
            assert!(state.handle(leave.clone()).is_none());
            let expected = ("Finishing the export…", true);
            assert_eq!(state.export_sign(), Some(expected));
            assert_eq!(state.photo_name(), Some("first.raf"));
            if is_cancelled {
                assert!(state.handle(Event::ExportCancelled).is_none());
                assert!(export.workers.is_abandoned());
                let expected = ("Canceling the export…", false);
                assert_eq!(state.export_sign(), Some(expected));
                // It still waits until nothing is left behind.
                assert!(state.photo_name().is_some());
            }
            let result = match is_cancelled {
                true => Err("the work was abandoned".to_owned()),
                false => Ok(()),
            };
            let mut next = state.handle(Event::Exported(id, result));
            assert!(state.error().is_none());
            if !is_cancelled {
                // The export has used the choice of no preset.
                assert!(next.is_none());
                next = remember(&mut state);
            }
            match leave {
                Event::Close => assert!(next.is_none() && state.photo_name().is_none()),
                Event::CloseWindow => assert!(matches!(next, Some(Action::Quit))),
                _ => assert!(matches!(next, Some(Action::AnswerQuit(true)))),
            }
        }
    }
    Ok(())
}

#[test]
fn test_opening_another_photo_waits_for_the_export() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    start(&mut state, id)?;
    let next = open(&mut state, "second.raf")?;
    assert!(read(&mut state, next, raw_photo()?).is_none());
    assert_eq!(state.photo_name(), Some("first.raf"));
    assert_eq!(sign(&state), Some("Finishing the export…"));
    let action = state.handle(Event::Exported(id, Ok(())));
    let (developed, _) = developing(without_preset(&mut state, action))?;
    assert_eq!(developed, next);
    assert_eq!(state.photo_name(), Some("second.raf"));
    Ok(())
}

#[test]
fn test_leaving_waits_for_the_save_and_the_export() -> Result<(), Box<dyn StdError>> {
    for export_first in [false, true] {
        let (mut state, id) = with_project()?;
        start(&mut state, id)?;
        state.handle(Event::NumberMoved(Number::Exposure, 3.0));
        assert!(state.handle(Event::QuitAsked).is_none());
        assert!(save(&mut state).is_some());
        let mut ends = [Event::Saved(id, Ok(None)), Event::Exported(id, Ok(()))];
        if export_first {
            ends.reverse();
        }
        let [first, last] = ends;
        assert!(state.handle(first).is_none());
        let answer = state.handle(last);
        assert!(matches!(answer, Some(Action::AnswerQuit(true))));
    }
    Ok(())
}

#[test]
fn test_failed_export_says_why_and_keeps_the_photo_open() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    start(&mut state, id)?;
    let failed = || Event::Exported(id, Err("there is no room".to_owned()));
    assert!(state.handle(failed()).is_none());
    let error = state.error().ok_or("no error")?;
    assert_eq!(error.failure, Failure::Exporting);
    assert_eq!(error.file, "a-export.jpg");
    assert_eq!(error.problem, "There is no room.");
    assert!(state.can_export());
    for leave in [Event::Close, Event::CloseWindow, Event::QuitAsked] {
        state.handle(Event::ErrorDismissed);
        start(&mut state, id)?;
        state.handle(leave.clone());
        let answer = state.handle(failed());
        // The system is not kept waiting for the user.
        let is_system = matches!(leave, Event::QuitAsked);
        assert_eq!(answer.is_some(), is_system);
        assert_eq!(matches!(answer, Some(Action::AnswerQuit(false))), is_system);
        assert!(state.error().is_some());
        assert_eq!(state.photo_name(), Some("first.raf"));
        assert!(state.handle(Event::Scale(2.0)).is_none());
    }
    assert!(matches!(
        state.handle(Event::QuitAsked),
        Some(Action::AnswerQuit(true))
    ));
    Ok(())
}

#[test]
fn test_export_that_was_finished_before_it_was_canceled_is_named() -> Result<(), Box<dyn StdError>>
{
    let (mut state, id) = with_photo()?;
    state.handle(Event::WarningsDismissed);
    assert!(state.handle(Event::ExportCancelled).is_none());
    start(&mut state, id)?;
    state.handle(Event::ExportCancelled);
    state.handle(Event::Exported(id, Ok(())));
    let warning = "The export was finished before it could be canceled: a-export.jpg.";
    assert_eq!(state.warnings(), [warning]);
    Ok(())
}

#[test]
fn test_closing_without_saving_still_waits_for_the_export() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    start(&mut state, id)?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::AdjustmentFinished);
    assert!(save(&mut state).is_some());
    state.handle(Event::Saved(id, Err(SaveError::Failed("no".to_owned()))));
    assert!(state.handle(Event::CloseWindow).is_none());
    assert!(state.question().is_some_and(|question| question.is_leaving));
    assert!(state.handle(Event::CloseWithoutSaving).is_none());
    assert_eq!(sign(&state), Some("Finishing the export…"));
    let end = state.handle(Event::Exported(id, Ok(())));
    assert!(matches!(end, Some(Action::Quit)));
    Ok(())
}

#[test]
fn test_place_chosen_for_a_photo_that_was_closed_exports_nothing() -> Result<(), Box<dyn StdError>>
{
    let (mut state, id) = with_photo()?;
    state.handle(Event::ExportAsked);
    state.handle(Event::ExportPlaceAsked);
    state.handle(Event::Close);
    let chosen = Event::ExportPlaceChosen(id, Some(place("a.jpg")));
    assert!(state.handle(chosen).is_none());
    assert!(sign(&state).is_none());
    Ok(())
}
