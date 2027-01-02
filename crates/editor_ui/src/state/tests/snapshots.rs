//! Taking snapshots, the list of them, restoring one, and going on in a copy of the project.

use editor_core::compose::Guide;
use editor_core::export::{ExportFormat, ExportSettings};
use editor_core::noise_reduction::NoiseReduction;
use editor_core::snapshot::{Kept, LocalTime, Snapshots};

use super::compose::turned;
use super::composing::{INSIDE, with};
use super::projects::{adjust, no_room, save_in, steps, with_failed_save, with_project};
use super::*;
use crate::files::ReadSnapshot;

pub(super) const NOON: LocalTime = LocalTime {
    year: 2027,
    month: 1,
    day: 2,
    hour: 12,
    minute: 0,
    second: 0,
    offset: 60,
};

pub(super) const LATER: LocalTime = LocalTime { hour: 15, ..NOON };

pub(super) type Outcome = Result<(), Box<dyn StdError>>;

pub(super) fn snapshot(state: &mut State, event: SnapshotEvent) -> Option<Action> {
    state.handle(Event::Snapshot(event))
}

/// The state of the open project.
pub(super) fn current(state: &State) -> Result<PhotoState, Box<dyn StdError>> {
    Ok(state.editing().ok_or("no project")?.state().clone())
}

pub(super) fn snapshots(state: &State) -> Result<Snapshots, Box<dyn StdError>> {
    Ok(state.editing().ok_or("no project")?.snapshots().clone())
}

pub(super) fn names(snapshots: &Snapshots) -> Vec<&str> {
    snapshots.all().iter().map(|one| &*one.name).collect()
}

/// Asks for a snapshot, and lets the time be this.
fn ask_to_take(state: &mut State, time: LocalTime) -> Outcome {
    let asked = snapshot(state, SnapshotEvent::Asked);
    let Some(Action::TellTime(id)) = asked else {
        return Err(format!("{asked:?}").into());
    };
    let next = snapshot(state, SnapshotEvent::Timed(id, Ok(time)));
    assert!(matches!(next, Some(Action::TypeSnapshotName)), "{next:?}");
    Ok(())
}

/// Takes one with this name.
pub(super) fn take(state: &mut State, name: &str, time: LocalTime) -> Outcome {
    ask_to_take(state, time)?;
    snapshot(state, SnapshotEvent::NameTyped(name.to_owned()));
    assert!(snapshot(state, SnapshotEvent::NameEntered).is_none());
    assert!(state.snapshot_dialog().is_none());
    Ok(())
}

/// Opens the list, selects the snapshot with this number, and gives what is then asked for to restore it.
pub(super) fn ask_to_restore(
    state: &mut State,
    number: u16,
) -> Result<(PhotoId, WantedSnapshot), Box<dyn StdError>> {
    snapshot(state, SnapshotEvent::ListAsked);
    snapshot(state, SnapshotEvent::Selected(number));
    match snapshot(state, SnapshotEvent::RestoreAsked) {
        Some(Action::ReadSnapshot(id, _, wanted)) => Ok((id, wanted)),
        other => Err(format!("{other:?}").into()),
    }
}

/// What reading it gives. The comparison is that of the crate that saves projects, in short.
fn answer(id: PhotoId, wanted: &WantedSnapshot) -> Result<Event, String> {
    let kept = |kept: &Kept| match kept {
        Kept::State(state) => Ok((**state).clone()),
        Kept::Text(_) | Kept::Loaded(_) => Err("not taken here"),
    };
    let state = kept(&wanted.snapshot.kept)?;
    let all = wanted.snapshots.all().iter().map(|one| kept(&one.kept));
    let all = all.collect::<Result<Vec<_>, _>>()?;
    let read = ReadSnapshot {
        faults: None,
        is_current: state == wanted.current,
        is_current_kept: all.contains(&wanted.current),
        state,
    };
    let number = wanted.snapshot.number();
    let read = SnapshotEvent::Read(id, number, Ok(read), LATER);
    Ok(Event::Snapshot(read))
}

/// Restores the snapshot with this number up to the question, if there is one.
fn restore(state: &mut State, number: u16) -> Result<Option<Action>, Box<dyn StdError>> {
    let (id, wanted) = ask_to_restore(state, number)?;
    Ok(state.handle(answer(id, &wanted)?))
}

pub(super) fn is_asking(state: &State) -> bool {
    matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::Restore { .. })
    )
}

pub(super) fn is_list(state: &State) -> bool {
    matches!(state.snapshot_dialog(), Some(SnapshotDialog::List { .. }))
}

pub(super) fn can_undo(state: &State) -> bool {
    state.editing().is_some_and(Editing::can_undo)
}

#[test]
fn test_take_keeps_the_state_under_the_time_or_another_name() -> Outcome {
    let (mut state, id) = with_project()?;
    // A slider that is still held is let go first.
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::MenuToggled(Menu::File));
    ask_to_take(&mut state, NOON)?;
    assert!(state.menu().is_none());
    assert!(matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::Name {
            name: "2027-01-02 12:00:00",
            is_new: true
        })
    ));
    snapshot(&mut state, SnapshotEvent::NameEntered);
    let kept = snapshots(&state)?;
    assert_eq!(kept.all()[0].time, NOON);
    assert_eq!(kept.all()[0].kept, Kept::State(current(&state)?.into()));
    assert_eq!(steps(&current(&state)?), Some(3.0));

    // It is saved at once, with the state.
    let save = save_in(due(&mut state)).ok_or("not saved")?;
    assert_eq!((&save.snapshots, save.place), (&kept, None));
    state.handle(Event::Saved(id, Ok(None)));
    // Taking, renaming and deleting alone is saved too, and is no step to undo.
    let undone = |state: &mut State| -> Result<PhotoState, Box<dyn StdError>> {
        state.handle(Event::Undo);
        let before = current(state)?;
        state.handle(Event::Redo);
        Ok(before)
    };
    let before = undone(&mut state)?;
    save_in(due(&mut state));
    state.handle(Event::Saved(id, Ok(None)));
    take(&mut state, "2027-01-02 12:00:00", LATER)?;
    let save = save_in(due(&mut state)).ok_or("not saved")?;
    assert_eq!(names(&save.snapshots), ["2027-01-02 12:00:00"; 2]);
    assert_eq!(undone(&mut state)?, before);
    assert_eq!(names(&snapshots(&state)?).len(), 2);
    Ok(())
}

#[test]
fn test_take_shortens_long_names_and_leaves_control_characters_out() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, &format!("a\n\t\0{}", "夜".repeat(1000)), NOON)?;
    take(&mut state, "", NOON)?;
    let all = snapshots(&state)?;
    assert_eq!(all.all()[0].name.chars().count(), 200);
    assert!(all.all()[0].name.starts_with("a夜"));
    let shown: Vec<String> = all.all().iter().map(shown_name).collect();
    assert_eq!(shown[0].chars().count(), 61);
    assert_eq!(shown[1], "(no name)");
    Ok(())
}

#[test]
fn test_take_can_be_cancelled_and_can_fail() -> Outcome {
    let (mut state, id) = with_project()?;
    ask_to_take(&mut state, NOON)?;
    state.handle(Event::Escaped);
    assert!(state.snapshot_dialog().is_none() && state.can_take_snapshot());
    // Escape while the time is found out.
    snapshot(&mut state, SnapshotEvent::Asked);
    assert!(!state.can_take_snapshot());
    state.handle(Event::Escaped);
    let late = snapshot(&mut state, SnapshotEvent::Timed(id, Ok(NOON)));
    assert!(late.is_none() && state.snapshot_dialog().is_none());
    snapshot(&mut state, SnapshotEvent::Asked);
    let failed = Err("no clock".to_owned());
    snapshot(&mut state, SnapshotEvent::Timed(id, failed));
    let error = state.error().ok_or("no error")?;
    assert_eq!(error.failure, Failure::TakingSnapshot);
    assert!(state.can_take_snapshot() && snapshots(&state)?.all().is_empty());
    assert!(save_in(due(&mut state)).is_none());
    Ok(())
}

#[test]
fn test_take_stops_when_there_is_no_room_for_another() -> Outcome {
    let mut many = Snapshots::default();
    for _ in 0..Snapshots::MOST {
        many.add("", NOON, PhotoState::default());
    }
    let mut state = State::new();
    let id = open(&mut state, "a.cahun")?;
    let mut opened = project_photo("a.cahun", PhotoState::default())?;
    if let Source::Project { snapshots, .. } = &mut opened.source {
        *snapshots = many;
    }
    state.handle(Event::Read(id, Ok(opened)));
    assert!(state.can_use_snapshots() && !state.can_take_snapshot());
    assert!(snapshot(&mut state, SnapshotEvent::Asked).is_none());
    assert!(state.snapshot_dialog().is_none());
    // Nor is one taken first before another is restored.
    adjust(&mut state, 1.0);
    snapshot(&mut state, SnapshotEvent::ListAsked);
    assert!(matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::List {
            selected: Some(Snapshots::MOST),
            ..
        })
    ));
    snapshot(&mut state, SnapshotEvent::DeleteAsked);
    snapshot(&mut state, SnapshotEvent::DeleteConfirmed);
    state.handle(Event::Escaped);
    assert!(state.can_take_snapshot());
    Ok(())
}

#[test]
fn test_list_renames_and_deletes_only_what_is_selected() -> Outcome {
    let (mut state, _) = with_project()?;
    for name in ["same", "same", "last"] {
        take(&mut state, name, NOON)?;
    }
    save_in(due(&mut state));
    snapshot(&mut state, SnapshotEvent::ListAsked);
    snapshot(&mut state, SnapshotEvent::Scrolled(12.0));
    snapshot(&mut state, SnapshotEvent::Selected(2));
    let next = snapshot(&mut state, SnapshotEvent::RenameAsked);
    assert!(matches!(next, Some(Action::TypeSnapshotName)));
    assert!(matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::Name {
            name: "same",
            is_new: false
        })
    ));
    // Escape goes back one step, and nothing else can be selected until then.
    snapshot(&mut state, SnapshotEvent::NameTyped("dropped".to_owned()));
    snapshot(&mut state, SnapshotEvent::Selected(3));
    let next = state.handle(Event::Escaped);
    assert!(matches!(next, Some(Action::ScrollSnapshots(12.0))));
    assert!(is_list(&state));
    assert_eq!(names(&snapshots(&state)?), ["same", "same", "last"]);
    snapshot(&mut state, SnapshotEvent::RenameAsked);
    snapshot(&mut state, SnapshotEvent::NameTyped("other".to_owned()));
    snapshot(&mut state, SnapshotEvent::NameEntered);
    assert_eq!(names(&snapshots(&state)?), ["same", "other", "last"]);

    // Deleting asks first.
    snapshot(&mut state, SnapshotEvent::DeleteConfirmed);
    snapshot(&mut state, SnapshotEvent::DeleteAsked);
    assert!(matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::Delete(one)) if &*one.name == "other"
    ));
    snapshot(&mut state, SnapshotEvent::Cancelled);
    assert_eq!(snapshots(&state)?.all().len(), 3);
    for (expected, selected) in [
        (vec!["same", "last"], Some(1)),
        (vec!["last"], Some(3)),
        (vec![], None),
    ] {
        snapshot(&mut state, SnapshotEvent::DeleteAsked);
        snapshot(&mut state, SnapshotEvent::DeleteConfirmed);
        assert_eq!(names(&snapshots(&state)?), expected);
        assert!(matches!(
            state.snapshot_dialog(),
            Some(SnapshotDialog::List { selected: found, .. }) if found == selected
        ));
    }
    // With none left, nothing can be done but closing the list.
    for event in [
        SnapshotEvent::RenameAsked,
        SnapshotEvent::DeleteAsked,
        SnapshotEvent::RestoreAsked,
    ] {
        assert!(snapshot(&mut state, event).is_none() && is_list(&state));
    }
    state.handle(Event::Escaped);
    assert!(state.snapshot_dialog().is_none() && !can_undo(&state));
    Ok(())
}

#[test]
fn test_rename_keeps_a_long_or_strange_name_that_was_not_changed() -> Outcome {
    let (mut state, _) = with_project()?;
    let long = format!("a\u{202e}\n{}", "b".repeat(10_000));
    let mut opened = project_photo("b.cahun", PhotoState::default())?;
    if let Source::Project { snapshots, .. } = &mut opened.source {
        snapshots.add(&long, NOON, PhotoState::default());
    }
    let id = open(&mut state, "b.cahun")?;
    state.handle(Event::Read(id, Ok(opened)));
    snapshot(&mut state, SnapshotEvent::ListAsked);
    let Some(SnapshotDialog::List { snapshots: all, .. }) = state.snapshot_dialog() else {
        return Err("no list".into());
    };
    let shown = shown_name(&all[0]);
    assert!(shown.starts_with("a\u{fffd}\u{fffd}b") && shown.ends_with('…'));
    snapshot(&mut state, SnapshotEvent::RenameAsked);
    let Some(SnapshotDialog::Name { name, .. }) = state.snapshot_dialog() else {
        return Err("no field".into());
    };
    assert_eq!(name.chars().count(), 200);
    snapshot(&mut state, SnapshotEvent::NameEntered);
    assert_eq!(names(&snapshots(&state)?), [long.as_str()]);
    assert!(save_in(due(&mut state)).is_none());
    Ok(())
}

#[test]
fn test_restore_gives_back_everything_as_one_step() -> Outcome {
    let (mut state, _) = with_project()?;
    // A state with a skipped edit, another sensor stage, a guide and export settings.
    let mut kept = current(&state)?;
    kept.chain.edits[0].enabled = false;
    kept.sensor_stage.noise_reduction = NoiseReduction::new(1, 0.5)?;
    kept.last_guide = Some(Guide::Diagonals);
    kept.export = ExportSettings {
        format: ExportFormat::Tiff,
        ..ExportSettings::default()
    };
    let mut opened = sized(project_photo("b.cahun", current(&state)?)?, 600, 400)?;
    if let Source::Project { snapshots, .. } = &mut opened.source {
        snapshots.add("kept", NOON, kept.clone());
    }
    let id = open(&mut state, "b.cahun")?;
    state.handle(Event::Read(id, Ok(opened)));
    adjust(&mut state, 2.0);
    take(&mut state, "mine", NOON)?;
    let before = current(&state)?;

    // The present state is in a snapshot, so there is no question.
    assert!(restore(&mut state, 1)?.is_none());
    assert!(state.snapshot_dialog().is_none());
    assert_eq!(current(&state)?, kept);
    let all = snapshots(&state)?;
    assert_eq!(
        all.get(1).ok_or("gone")?.kept,
        Kept::State(kept.clone().into())
    );
    // One step back gives all but the export settings, which undo never changes.
    state.handle(Event::Undo);
    let undone = PhotoState {
        export: kept.export,
        ..before.clone()
    };
    assert_eq!(current(&state)?, undone);
    state.handle(Event::Redo);
    assert_eq!(current(&state)?, kept);
    // The same one again is no change.
    restore(&mut state, 1)?;
    state.handle(Event::Undo);
    assert_eq!(current(&state)?, undone);
    Ok(())
}

#[test]
fn test_restore_asks_only_if_the_present_state_is_in_no_snapshot() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    let first = current(&state)?;
    adjust(&mut state, 2.0);
    let second = current(&state)?;

    restore(&mut state, 1)?;
    assert!(is_asking(&state));
    assert_eq!(current(&state)?, second);
    // Cancel goes back to the list, and then closes it.
    state.handle(Event::Escaped);
    assert!(is_list(&state));
    state.handle(Event::Escaped);
    assert!(state.snapshot_dialog().is_none());
    assert_eq!(current(&state)?, second);

    // Anyway.
    restore(&mut state, 1)?;
    snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
    assert_eq!(current(&state)?, first);
    assert_eq!(snapshots(&state)?.all().len(), 1);
    state.handle(Event::Undo);
    assert_eq!(current(&state)?, second);

    // With a snapshot of it first, under the time at which it is taken.
    restore(&mut state, 1)?;
    snapshot(&mut state, SnapshotEvent::RestoreConfirmed(true));
    assert_eq!(current(&state)?, first);
    let all = snapshots(&state)?;
    assert_eq!(names(&all), ["first", "2027-01-02 15:00:00"]);
    assert_eq!(all.all()[1].time, LATER);
    assert_eq!(all.all()[1].kept, Kept::State(second.clone().into()));
    // Now both are in one.
    restore(&mut state, 2)?;
    assert!(!is_asking(&state));
    assert_eq!(current(&state)?, second);
    // Export settings count too, although undo does not cover them.
    let editing = state.editing_mut().ok_or("no project")?;
    editing.set_export(ExportSettings {
        format: ExportFormat::Tiff,
        ..ExportSettings::default()
    });
    restore(&mut state, 2)?;
    assert!(is_asking(&state));
    Ok(())
}

#[test]
fn test_restore_that_fails_says_why_and_changes_nothing() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 2.0);
    let before = current(&state)?;
    for (leave, is_system) in [(None, false), (Some(Event::QuitAsked), true)] {
        save_in(due(&mut state));
        let (id, _) = ask_to_restore(&mut state, 1)?;
        if let Some(leave) = leave {
            state.handle(Event::Saved(id, Ok(None)));
            due(&mut state);
            state.handle(Event::Saved(id, Ok(None)));
            assert!(state.handle(leave).is_none());
        }
        let failed = Err("line 3: no such edit".to_owned());
        let next = snapshot(&mut state, SnapshotEvent::Read(id, 1, failed, LATER));
        // The user has to see that, so the window stays open.
        assert_eq!(matches!(next, Some(Action::AnswerQuit(false))), is_system);
        let error = state.error().ok_or("no error")?;
        assert_eq!(error.failure, Failure::RestoringSnapshot);
        assert_eq!(error.file, "first");
        assert!(error.problem.contains("ine 3"), "{}", error.problem);
        assert!(state.snapshot_dialog().is_none() && state.photo_name().is_some());
        assert_eq!(current(&state)?, before);
        state.handle(Event::ErrorDismissed);
    }
    Ok(())
}

#[test]
fn test_restore_ignores_what_was_read_too_late() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 2.0);
    let before = current(&state)?;
    let (id, wanted) = ask_to_restore(&mut state, 1)?;
    // While it is read, nothing else can be done in the list.
    snapshot(&mut state, SnapshotEvent::DeleteAsked);
    assert!(matches!(
        state.snapshot_dialog(),
        Some(SnapshotDialog::List {
            is_reading: true,
            ..
        })
    ));
    state.handle(Event::Escaped);
    assert!(is_list(&state));
    assert!(state.handle(answer(id, &wanted)?).is_none());
    assert!(is_list(&state));
    assert_eq!(current(&state)?, before);
    Ok(())
}

#[test]
fn test_restore_leaves_nothing_of_what_was_under_way() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    let first = current(&state)?;
    // A number that is typed, a slider that is held, and the picker.
    state.handle(Event::NumberTyped(Number::Exposure, "1".to_owned()));
    restore(&mut state, 1)?;
    assert!(is_asking(&state));
    snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
    assert_eq!(current(&state)?, first);
    assert_eq!(exposure_text(&state).as_deref(), Some("0"));
    state.handle(Event::Undo);
    assert_eq!(exposure(&state), Some(1.0));
    state.handle(Event::NumberMoved(Number::Exposure, 5.0));
    restore(&mut state, 1)?;
    snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
    assert!(state.editing().is_some_and(|editing| !editing.is_moving()));
    state.handle(Event::Undo);
    assert_eq!(steps(&current(&state)?), Some(5.0));
    state.handle(Event::StripScrolled(0.0));
    state.handle(Event::StripPressed(20.0));
    state.handle(Event::StripReleased(None));
    state.handle(Event::PickerToggled);
    assert!(
        state
            .editing()
            .is_some_and(|editing| editing.picker().is_some())
    );
    restore(&mut state, 1)?;
    snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
    let editing = state.editing().ok_or("no project")?;
    assert!(editing.picker().is_none());
    assert_eq!(editing.selected(), Step::Edit(0));
    Ok(())
}

#[test]
fn test_restore_while_the_frame_or_the_photo_is_moved() -> Outcome {
    let small = turned(0.0, [36.0, 24.0], [20.0, 12.0])?;
    for turns in [false, true] {
        let mut state = with(small.clone(), 2)?;
        take(&mut state, "first", NOON)?;
        let first = current(&state)?;
        // What the pointer holds counts as let go where it is.
        if turns {
            state.handle(Event::StraighteningToggled);
            state.handle(Event::ProtractorPressed(Hand::Turn, [200.0, 0.0]));
            state.handle(Event::ProtractorDragged(Hand::Turn, [190.0, 30.0]));
        } else {
            state.handle(Event::FramePressed(INSIDE, [30.0, 20.0]));
            state.handle(Event::FrameDragged([33.0, 21.0]));
        }
        let moved = current(&state)?;
        assert_ne!(moved, first);
        restore(&mut state, 1)?;
        assert!(is_asking(&state));
        // What the pointer does now means nothing.
        state.handle(Event::FrameDragged([10.0, 10.0]));
        state.handle(Event::ProtractorDragged(Hand::Turn, [0.0, 200.0]));
        snapshot(&mut state, SnapshotEvent::RestoreConfirmed(false));
        assert_eq!(current(&state)?, first);
        state.handle(Event::FrameReleased(Some([10.0, 10.0])));
        state.handle(Event::ProtractorReleased(Hand::Turn, Some([0.0, 200.0])));
        assert_eq!(current(&state)?, first);
        let editing = state.editing().ok_or("no project")?;
        assert!(!editing.is_straightening() && !editing.is_moving());
        state.handle(Event::Undo);
        assert_eq!(current(&state)?, moved);
        state.handle(Event::Undo);
        assert_eq!(current(&state)?, first);
    }
    Ok(())
}

#[test]
fn test_snapshot_dialogs_keep_other_commands_away() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 2.0);
    let before = current(&state)?;
    snapshot(&mut state, SnapshotEvent::ListAsked);
    for event in [
        Event::Undo,
        Event::EditRemoved,
        Event::PresetAsked,
        Event::PresetSaveAsked,
        Event::ExportAsked,
        Event::SaveAsAsked,
        Event::Snapshot(SnapshotEvent::Asked),
    ] {
        let action = state.handle(event);
        assert!(action.is_none(), "{action:?}");
        assert!(is_list(&state) && state.export_panel().is_none());
    }
    assert_eq!(current(&state)?, before);
    // The other way round, and without a project.
    state.handle(Event::Escaped);
    state.handle(Event::SaveAsAsked);
    assert!(!state.can_use_snapshots());
    assert!(snapshot(&mut state, SnapshotEvent::Asked).is_none());
    let (mut raw, _) = with_photo()?;
    assert!(!raw.can_use_snapshots() && !raw.can_take_snapshot() && !raw.can_save_as());
    snapshot(&mut raw, SnapshotEvent::ListAsked);
    assert!(raw.snapshot_dialog().is_none() && raw.handle(Event::SaveAsAsked).is_none());
    Ok(())
}

#[test]
fn test_restore_waits_for_the_question_about_a_failed_save() -> Outcome {
    let (mut state, _) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 2.0);
    let before = current(&state)?;
    let (id, wanted) = ask_to_restore(&mut state, 1)?;
    state.handle(Event::Saved(id, Err(SaveError::Changed)));
    assert!(state.question().is_some());
    state.handle(answer(id, &wanted)?);
    assert_eq!(current(&state)?, before);
    // Escape answers the question, which is on top, and leaves the list.
    state.handle(Event::Escaped);
    assert!(state.question().is_none() && is_list(&state));
    // The snapshot was not lost with the save.
    state.handle(Event::SaveAnyway);
    assert_eq!(snapshots(&state)?.all().len(), 1);
    Ok(())
}

#[test]
fn test_quitting_waits_until_a_snapshot_is_restored() -> Outcome {
    for (leave, is_system) in [
        (Event::QuitAsked, true),
        (Event::CloseWindow, false),
        (Event::Close, false),
    ] {
        for confirms in [true, false] {
            let (mut state, id) = with_project()?;
            take(&mut state, "first", NOON)?;
            adjust(&mut state, 2.0);
            state.handle(Event::Saved(id, Ok(None)));
            due(&mut state);
            state.handle(Event::Saved(id, Ok(None)));
            let (id, wanted) = ask_to_restore(&mut state, 1)?;
            assert!(state.handle(leave.clone()).is_none());
            assert!(state.photo_name().is_some());
            // The system gets its answer now, as the user may take long.
            let asked = state.handle(answer(id, &wanted)?);
            assert!(is_asking(&state));
            assert_eq!(matches!(asked, Some(Action::AnswerQuit(false))), is_system);
            assert_eq!(asked.is_some(), is_system);
            if !confirms {
                state.handle(Event::Escaped);
                assert!(is_list(&state));
                assert!(state.handle(Event::Scale(2.0)).is_none());
                continue;
            }
            assert!(snapshot(&mut state, SnapshotEvent::RestoreConfirmed(true)).is_none());
            let save = save_in(due(&mut state)).ok_or("not saved")?;
            assert_eq!(steps(&save.state), Some(0.0));
            assert_eq!(save.snapshots.all().len(), 2);
            let end = state.handle(Event::Saved(id, Ok(None)));
            let quits = matches!(end, Some(Action::Quit));
            assert_eq!(quits, !matches!(leave, Event::Close), "{end:?}");
            assert!(state.photo_name().is_none() || quits);
        }
    }
    Ok(())
}

#[test]
fn test_quitting_drops_a_name_that_was_not_entered() -> Outcome {
    let (mut state, _) = with_project()?;
    ask_to_take(&mut state, NOON)?;
    let answer = state.handle(Event::QuitAsked);
    assert!(
        matches!(answer, Some(Action::AnswerQuit(true))),
        "{answer:?}"
    );
    Ok(())
}

/// Chooses this place in the dialog of Save As, and gives the save.
fn save_as(state: &mut State, id: PhotoId, to: &str) -> Result<Save, Box<dyn StdError>> {
    let asked = state.handle(Event::SaveAsAsked);
    assert!(matches!(asked, Some(Action::ChoosePlace(asked, _)) if asked == id));
    state.handle(Event::PlaceChosen(id, Some(place(to))));
    Ok(save_in(due(state)).ok_or("no save")?)
}

#[test]
fn test_save_as_goes_on_in_the_copy_with_all_steps() -> Outcome {
    let (mut state, id) = with_project()?;
    take(&mut state, "first", NOON)?;
    adjust(&mut state, 1.0);
    state.handle(Event::Saved(id, Ok(None)));
    due(&mut state);
    state.handle(Event::Saved(id, Ok(None)));
    // What is still held when the place is chosen goes only into the copy.
    state.handle(Event::MenuToggled(Menu::File));
    let asked = state.handle(Event::SaveAsAsked);
    assert!(matches!(asked, Some(Action::ChoosePlace(..))) && state.menu().is_none());
    state.handle(Event::NumberMoved(Number::Exposure, 4.0));
    assert!(save_in(due(&mut state)).is_none());
    state.handle(Event::PlaceChosen(id, Some(place("b.cahun"))));
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert_eq!(save.place, Some(place("b.cahun")));
    assert_eq!(steps(&save.state), Some(4.0));
    assert_eq!(names(&save.snapshots), ["first"]);
    let copy = Arc::new(NoProject("b.cahun"));
    state.handle(Event::Saved(id, Ok(Some(copy))));
    assert_eq!(state.photo_name(), Some("b.cahun"));
    assert!(state.error().is_none() && save_in(due(&mut state)).is_none());
    // Undo reaches back before the copy, and later changes go there.
    state.handle(Event::Undo);
    state.handle(Event::Undo);
    assert_eq!(steps(&current(&state)?), Some(0.0));
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert_eq!(save.project.path(), Path::new("b.cahun"));
    assert!(save.place.is_none());
    Ok(())
}

#[test]
fn test_save_as_without_a_place_or_at_the_project_itself() -> Outcome {
    let (mut state, id) = with_project()?;
    state.handle(Event::SaveAsAsked);
    assert!(!state.can_save_as() && state.handle(Event::SaveAsAsked).is_none());
    state.handle(Event::PlaceChosen(id, None));
    assert!(save_in(due(&mut state)).is_none() && state.can_save_as());
    // The project says that it was its own file by giving no other.
    save_as(&mut state, id, "a.cahun")?;
    state.handle(Event::Saved(id, Ok(None)));
    assert_eq!(state.photo_name(), Some("a.cahun"));
    assert!(state.error().is_none() && state.save_warning().is_none());
    // Another program's change to that is asked about as in every save.
    save_as(&mut state, id, "a.cahun")?;
    state.handle(Event::Saved(id, Err(SaveError::Changed)));
    assert!(state.question().is_some() && state.error().is_none());
    Ok(())
}

#[test]
fn test_save_as_that_fails_goes_on_in_the_first_project() -> Outcome {
    let (mut state, id) = with_project()?;
    save_as(&mut state, id, "folder/b.cahun")?;
    state.handle(Event::Saved(id, Err(no_room())));
    let error = state.error().ok_or("no error")?;
    assert_eq!(
        (error.failure, error.file.as_str()),
        (Failure::SavingAs, "b.cahun")
    );
    assert_eq!(error.problem, "There is no room.");
    assert_eq!(state.photo_name(), Some("a.cahun"));
    assert!(state.save_warning().is_none() && state.question().is_none());
    // Nothing was pending, so nothing is saved.
    assert!(save_in(due(&mut state)).is_none());

    // What was pending goes into the first project then, and quitting stops.
    state.handle(Event::NumberMoved(Number::Exposure, 4.0));
    save_as(&mut state, id, "b.cahun")?;
    assert!(state.error().is_none());
    assert!(state.handle(Event::QuitAsked).is_none());
    let answer = state.handle(Event::Saved(id, Err(no_room())));
    assert!(
        matches!(answer, Some(Action::AnswerQuit(false))),
        "{answer:?}"
    );
    let save = save_in(due(&mut state)).ok_or("no save")?;
    assert!(save.place.is_none());
    assert_eq!(steps(&save.state), Some(4.0));
    assert!(state.handle(Event::Saved(id, Ok(None))).is_none());
    assert_eq!(state.photo_name(), Some("a.cahun"));
    Ok(())
}

#[test]
fn test_save_elsewhere_that_fails_after_a_failed_save_keeps_the_warning() -> Outcome {
    let (mut state, id) = with_failed_save(no_room())?;
    state.handle(Event::SaveElsewhere);
    state.handle(Event::PlaceChosen(id, Some(place("b.cahun"))));
    assert!(save_in(due(&mut state)).is_some());
    state.handle(Event::Saved(
        id,
        Err(SaveError::Failed("it is read only".into())),
    ));
    let warning = state.save_warning().ok_or("no warning")?;
    assert!(warning.contains("read only") && state.error().is_none());
    Ok(())
}
