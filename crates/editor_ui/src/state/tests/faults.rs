//! Opening projects and restoring snapshots that have edits which this Cahun cannot use.

use editor_core::snapshot::{Kept, Snapshot};

use super::projects::{adjust, no_room, save_in, steps, with_failed_save, with_project};
use super::snapshots::{
    LATER, NOON, Outcome, ask_to_restore, can_undo, current, is_asking, is_list, names, snapshot,
    snapshots, take,
};
use super::*;
use crate::files::{Faults, ProjectFaults, ReadSnapshot, UpdatedState};

const TEXT: &str = "# mine\n[[edit]]\ntype = \"magic\"\n";

/// A state with the exposure at this number of steps.
fn exposed(steps: f32) -> Result<PhotoState, Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    adjust(&mut state, steps);
    current(&state)
}

/// So many mistakes. With current versions, the exposure is at 2 steps.
fn faults(count: usize, can_update: bool) -> Result<Faults, Box<dyn StdError>> {
    let updated = UpdatedState {
        state: exposed(2.0)?,
        is_whole: false,
    };
    Ok(Faults {
        mistakes: (1..=count).map(|line| format!("line {line}")).collect(),
        updated: can_update.then_some(updated),
    })
}

/// The project `b.cahun`, read with these faults. Without them, the exposure is at 1 step.
fn faulty(faults: Faults, text: &str) -> Result<Opened, Box<dyn StdError>> {
    let mut opened = project_photo("b.cahun", exposed(1.0)?)?;
    if let Source::Project {
        faults: found,
        snapshots,
        ..
    } = &mut opened.source
    {
        *found = Some(Arc::new(ProjectFaults {
            faults,
            text: text.into(),
            time: NOON,
        }));
        snapshots.add("old", NOON, PhotoState::default());
    }
    Ok(opened)
}

/// Opens such a project up to the question.
fn ask(state: &mut State, can_update: bool) -> Result<PhotoId, Box<dyn StdError>> {
    let id = open(state, "b.cahun")?;
    let opened = faulty(faults(3, can_update)?, TEXT)?;
    assert!(state.handle(Event::Read(id, Ok(opened))).is_none());
    assert!(state.project_faults().is_some());
    Ok(id)
}

fn answer(state: &mut State, id: PhotoId, remedy: Option<Remedy>) -> Option<Action> {
    state.handle(Event::ProjectFaults(id, FaultEvent::Answered(remedy)))
}

fn is_developing(action: &Option<Action>, wanted: PhotoId) -> bool {
    matches!(action, Some(Action::Develop(id, ..)) if *id == wanted)
}

#[test]
fn test_going_on_keeps_what_the_file_had_and_saves_at_once() -> Outcome {
    for (remedy, name, expected) in [
        (Remedy::Skip, Snapshot::IGNORED, 1.0),
        (Remedy::Update, Snapshot::UPDATED, 2.0),
    ] {
        let mut state = State::new();
        let id = ask(&mut state, true)?;
        let (_, question) = state.project_faults().ok_or("no question")?;
        assert_eq!(question.name, "b.cahun");
        assert_eq!(question.mistakes, ["line 1", "line 2", "line 3"]);
        assert!(question.can_update && question.skips_some);
        // Nothing happens before the user has chosen.
        assert!(due(&mut state).is_empty() && state.photo_name().is_none());

        let next = answer(&mut state, id, Some(remedy));
        assert!(is_developing(&next, id));
        assert!(state.project_faults().is_none());
        let save = save_in(due(&mut state)).ok_or("not saved")?;
        assert_eq!(steps(&save.state), Some(expected));
        assert_eq!(names(&save.snapshots), ["old", name]);
        let kept = &save.snapshots.all()[1];
        assert_eq!((kept.time, &kept.kept), (NOON, &Kept::Loaded(TEXT.into())));
        // There is no step back to before it was opened.
        assert!(!can_undo(&state));
        state.handle(Event::Saved(id, Ok(None)));
        assert!(save_in(due(&mut state)).is_none());
    }
    Ok(())
}

#[test]
fn test_current_versions_are_used_only_if_they_are_offered() -> Outcome {
    let mut state = State::new();
    let id = ask(&mut state, false)?;
    let (_, question) = state.project_faults().ok_or("no question")?;
    assert!(!question.can_update && !question.skips_some);
    assert!(answer(&mut state, id, Some(Remedy::Update)).is_none());
    assert!(state.project_faults().is_some() && state.photo_name().is_none());
    Ok(())
}

#[test]
fn test_cancelling_leaves_the_open_photo_as_it_was() -> Outcome {
    for escapes in [true, false] {
        let (mut state, _) = with_project()?;
        // A slider that is still held stays so.
        state.handle(Event::NumberMoved(Number::Exposure, 3.0));
        let (before, picture) = (current(&state)?, shown(&state).is_some());
        let id = ask(&mut state, true)?;
        assert_eq!(state.photo_name(), Some("a.cahun"));
        // Nothing else can be changed meanwhile.
        for event in [
            Event::Undo,
            Event::EditRemoved,
            Event::PresetAsked,
            Event::PresetSaveAsked,
            Event::ExportAsked,
            Event::SaveAsAsked,
            Event::Snapshot(SnapshotEvent::Asked),
            Event::Snapshot(SnapshotEvent::ListAsked),
        ] {
            let action = state.handle(event);
            assert!(action.is_none(), "{action:?}");
            assert!(state.snapshot_dialog().is_none() && state.export_panel().is_none());
        }
        let next = if escapes {
            state.handle(Event::Escaped)
        } else {
            answer(&mut state, id, None)
        };
        assert!(next.is_none() && state.project_faults().is_none());
        assert_eq!(state.photo_name(), Some("a.cahun"));
        assert_eq!(current(&state)?, before);
        assert_eq!(shown(&state).is_some(), picture);
        assert!(snapshots(&state)?.all().is_empty());
        // An answer that comes too late does nothing.
        assert!(answer(&mut state, id, Some(Remedy::Skip)).is_none());
        assert_eq!(state.photo_name(), Some("a.cahun"));
        state.handle(Event::AdjustmentFinished);
        let save = save_in(due(&mut state)).ok_or("not saved")?;
        assert_eq!(steps(&save.state), Some(3.0));
    }
    Ok(())
}

#[test]
fn test_all_mistakes_are_listed_in_pages() -> Outcome {
    let mut state = State::new();
    // The name leaves room for them too, however long it is.
    let id = open(&mut state, &format!("{}.cahun", "b".repeat(250)))?;
    let opened = faulty(faults(401, false)?, TEXT)?;
    state.handle(Event::Read(id, Ok(opened)));
    let (_, question) = state.project_faults().ok_or("no question")?;
    assert_eq!(question.name, format!("{}…", "b".repeat(60)));
    let mut seen = Vec::new();
    for page in [0, 1, 2] {
        state.handle(Event::ProjectFaults(id, FaultEvent::PageTurned(page)));
        // There is no such page.
        state.handle(Event::ProjectFaults(id, FaultEvent::PageTurned(3)));
        let (_, question) = state.project_faults().ok_or("no question")?;
        assert_eq!((question.page, question.count), (page, 401));
        assert_eq!(question.shown.start, seen.len());
        seen.extend(question.mistakes.iter().cloned());
        assert_eq!(question.shown.end, seen.len());
    }
    assert_eq!(seen, faults(401, false)?.mistakes);
    Ok(())
}

#[test]
fn test_question_makes_way_for_closing_quitting_and_another_file() -> Outcome {
    for (leave, quits) in [
        (Event::Close, false),
        (Event::CloseWindow, true),
        (Event::QuitAsked, true),
    ] {
        let (mut state, _) = with_project()?;
        ask(&mut state, true)?;
        let next = state.handle(leave);
        let ends = matches!(next, Some(Action::Quit | Action::AnswerQuit(true)));
        assert_eq!(ends, quits, "{next:?}");
        assert!(save_in(due(&mut state)).is_none());
        if !quits {
            assert!(state.project_faults().is_none() && state.photo_name().is_none());
        }
    }
    let (mut state, _) = with_project()?;
    let first = ask(&mut state, true)?;
    let second = open(&mut state, "c.raf")?;
    assert!(state.project_faults().is_none());
    assert!(answer(&mut state, first, Some(Remedy::Skip)).is_none());
    let next = read(&mut state, second, raw_photo()?);
    assert!(is_developing(&next, second));
    Ok(())
}

#[test]
fn test_answer_waits_for_the_open_photo_to_be_saved() -> Outcome {
    let (mut state, first) = with_project()?;
    save_in(adjust(&mut state, 1.0)).ok_or("no save")?;
    let id = ask(&mut state, true)?;
    assert!(answer(&mut state, id, Some(Remedy::Update)).is_none());
    assert_eq!(state.photo_name(), Some("a.cahun"));
    // It may be the one that was saved, so it is read again. The same faults need no second answer.
    let next = state.handle(Event::Saved(first, Ok(None)));
    assert!(matches!(next, Some(Action::Read(again, _)) if again == id));
    let same = faulty(faults(3, true)?, TEXT)?;
    let next = state.handle(Event::Read(id, Ok(same)));
    assert!(is_developing(&next, id));
    assert_eq!(steps(&current(&state)?), Some(2.0));
    Ok(())
}

#[test]
fn test_other_faults_need_another_answer() -> Outcome {
    for changed in [Some(faulty(faults(3, true)?, "theirs")?), None] {
        let (mut state, first) = with_project()?;
        save_in(adjust(&mut state, 1.0)).ok_or("no save")?;
        let id = ask(&mut state, true)?;
        answer(&mut state, id, Some(Remedy::Update));
        state.handle(Event::Saved(first, Ok(None)));
        let asks = changed.is_some();
        let sound = || project_photo("b.cahun", PhotoState::starting(0.72));
        let opened = changed.map_or_else(sound, Ok)?;
        let next = state.handle(Event::Read(id, Ok(opened)));
        assert_eq!(state.project_faults().is_some(), asks);
        assert_eq!(is_developing(&next, id), !asks);
        if !asks {
            // Without faults, no snapshot is taken and nothing is saved.
            assert!(snapshots(&state)?.all().is_empty());
            assert!(save_in(due(&mut state)).is_none());
        }
    }
    Ok(())
}

#[test]
fn test_answer_comes_before_the_question_about_a_failed_save() -> Outcome {
    let (mut state, _) = with_failed_save(no_room())?;
    let id = ask(&mut state, true)?;
    assert!(state.question().is_none());
    assert!(answer(&mut state, id, Some(Remedy::Skip)).is_none());
    assert!(state.question().is_some_and(|question| question.is_leaving));
    let next = state.handle(Event::CloseWithoutSaving);
    assert!(is_developing(&next, id));
    assert_eq!(names(&snapshots(&state)?), ["old", Snapshot::IGNORED]);
    Ok(())
}

#[test]
fn test_failed_save_warns_and_does_not_lose_the_kept_state() -> Outcome {
    let mut state = State::new();
    let id = ask(&mut state, true)?;
    answer(&mut state, id, Some(Remedy::Skip));
    save_in(due(&mut state)).ok_or("not saved")?;
    state.handle(Event::Saved(id, Err(no_room())));
    assert!(state.save_warning().is_some());
    // Leaving asks, and the next change tries again with the snapshot.
    state.handle(Event::Close);
    assert!(state.question().is_some_and(|question| question.is_leaving));
    state.handle(Event::QuestionCancelled);
    state.handle(Event::NumberMoved(Number::Exposure, 4.0));
    state.handle(Event::AdjustmentFinished);
    let save = save_in(due(&mut state)).ok_or("not saved again")?;
    assert_eq!(names(&save.snapshots), ["old", Snapshot::IGNORED]);
    assert_eq!(save.snapshots.all()[1].kept, Kept::Loaded(TEXT.into()));
    Ok(())
}

/// A window with a snapshot "first" and then the exposure at 3 steps, all of it saved.
fn with_snapshot() -> Result<(State, PhotoId), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 3.0);
    for _ in 0..2 {
        state.handle(Event::Saved(id, Ok(None)));
        due(&mut state);
    }
    Ok((state, id))
}

/// Says that the snapshot was read with faults. Without them, the exposure is at this number of steps.
fn read_faulty(
    state: &mut State,
    left: f32,
    is_current_kept: bool,
) -> Result<Option<Action>, Box<dyn StdError>> {
    let (id, wanted) = ask_to_restore(state, 1)?;
    let read = ReadSnapshot {
        state: exposed(left)?,
        faults: Some(faults(250, true)?),
        is_current: false,
        is_current_kept,
    };
    let number = wanted.snapshot.number();
    let event = SnapshotEvent::Read(id, number, Ok(read), LATER);
    Ok(snapshot(state, event))
}

fn answer_snapshot(state: &mut State, remedy: Option<Remedy>) -> Option<Action> {
    snapshot(state, SnapshotEvent::Faults(FaultEvent::Answered(remedy)))
}

fn is_faulty(state: &State) -> bool {
    matches!(state.snapshot_dialog(), Some(SnapshotDialog::Faults(_)))
}

#[test]
fn test_restoring_asks_about_faults_and_leaves_the_snapshot() -> Outcome {
    for (remedy, expected) in [(Remedy::Skip, 1.0), (Remedy::Update, 2.0)] {
        for is_kept in [true, false] {
            let (mut state, _) = with_snapshot()?;
            let before = snapshots(&state)?;
            assert!(read_faulty(&mut state, 1.0, is_kept)?.is_none());
            let turned = SnapshotEvent::Faults(FaultEvent::PageTurned(1));
            snapshot(&mut state, turned);
            let Some(SnapshotDialog::Faults(question)) = state.snapshot_dialog() else {
                return Err("no question".into());
            };
            assert_eq!((&*question.name, question.shown), ("first", 200..250));
            assert_eq!(steps(&current(&state)?), Some(3.0));
            answer_snapshot(&mut state, Some(remedy));
            // Then comes the question about the present state, if that is in no snapshot.
            assert_eq!(is_asking(&state), !is_kept);
            if !is_kept {
                snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
            }
            assert!(state.snapshot_dialog().is_none());
            assert_eq!(steps(&current(&state)?), Some(expected));
            assert_eq!(snapshots(&state)?, before);
            state.handle(Event::Undo);
            assert_eq!(steps(&current(&state)?), Some(3.0));
        }
    }
    Ok(())
}

#[test]
fn test_restoring_can_be_cancelled_and_changes_nothing_if_nothing_differs() -> Outcome {
    let (mut state, _) = with_snapshot()?;
    let before = (current(&state)?, snapshots(&state)?);
    for escapes in [true, false] {
        read_faulty(&mut state, 1.0, false)?;
        assert!(is_faulty(&state));
        if escapes {
            state.handle(Event::Escaped);
        } else {
            answer_snapshot(&mut state, None);
        }
        assert!(is_list(&state));
    }
    state.handle(Event::Escaped);
    read_faulty(&mut state, 3.0, false)?;
    answer_snapshot(&mut state, Some(Remedy::Skip));
    assert!(state.snapshot_dialog().is_none());
    assert_eq!((current(&state)?, snapshots(&state)?), before);
    assert!(save_in(due(&mut state)).is_none());
    Ok(())
}

#[test]
fn test_quitting_waits_for_the_answer_about_a_snapshot() -> Outcome {
    for (leave, is_system) in [
        (Event::QuitAsked, true),
        (Event::CloseWindow, false),
        (Event::Close, false),
    ] {
        let (mut state, id) = with_snapshot()?;
        let (_, wanted) = ask_to_restore(&mut state, 1)?;
        assert!(state.handle(leave.clone()).is_none());
        let read = ReadSnapshot {
            state: exposed(1.0)?,
            faults: Some(faults(1, false)?),
            is_current: false,
            is_current_kept: true,
        };
        let number = wanted.snapshot.number();
        let event = SnapshotEvent::Read(id, number, Ok(read), LATER);
        let asked = snapshot(&mut state, event);
        // The system gets its answer now, as the user may take long.
        assert_eq!(matches!(asked, Some(Action::AnswerQuit(false))), is_system);
        assert!(is_faulty(&state) && state.photo_name().is_some());
        assert!(answer_snapshot(&mut state, Some(Remedy::Skip)).is_none());
        let save = save_in(due(&mut state)).ok_or("not saved")?;
        assert_eq!(steps(&save.state), Some(1.0));
        let end = state.handle(Event::Saved(id, Ok(None)));
        let quits = matches!(end, Some(Action::Quit));
        assert_eq!(quits, !matches!(leave, Event::Close), "{end:?}");
    }
    Ok(())
}
