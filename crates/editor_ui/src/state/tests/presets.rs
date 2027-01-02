//! Presets in the window: the one that a raw file opens with, the selector, and applying one to a project.

use editor_core::develop::Demosaicing;
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::export::ExportSettings;
use editor_core::exposure::Exposure;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::tone_curve::ToneCurve;

use super::*;
use crate::curve_pointer::place;

pub(super) fn file(name: &str) -> PresetFile {
    PresetFile {
        path: format!("presets/{name}.toml").into(),
        name: name.to_owned(),
    }
}

/// A preset with only an exposure edit of this many stops, for a TIFF file.
fn preset(name: &str, stops: f32) -> Result<CheckedPreset, Box<dyn StdError>> {
    let exposure = Edit::new(EditKind::Exposure(Exposure::new(1, stops)?));
    Ok(CheckedPreset {
        file: file(name),
        state: PhotoState {
            chain: EditChain {
                edits: vec![exposure],
            },
            export: ExportSettings {
                format: ExportFormat::Tiff,
                ..ExportSettings::default()
            },
            ..PhotoState::default()
        },
        mistakes: Vec::new(),
    })
}

/// The same with a mistake.
fn faulty(name: &str, stops: f32) -> Result<CheckedPreset, Box<dyn StdError>> {
    Ok(CheckedPreset {
        mistakes: vec!["line 3: wrong".to_owned()],
        ..preset(name, stops)?
    })
}

/// Opens the raw file `a.raf` for which the last preset used has to be read, which is asked for with `last`.
pub(super) fn open_raw(
    state: &mut State,
    last: Option<Option<&str>>,
) -> Result<PhotoId, Box<dyn StdError>> {
    let id = open(state, "a.raf")?;
    let expected = last.map(|last| last.map(|name| file(name).path));
    match state.handle(Event::Read(id, Ok(raw_photo()?))) {
        Some(Action::ReadStartingPreset(asked, last)) if asked == id && last == expected => Ok(id),
        other => Err(format!("{other:?}").into()),
    }
}

/// The last preset used was read, with this result.
pub(super) fn start_with(
    state: &mut State,
    id: PhotoId,
    name: &str,
    preset: Result<CheckedPreset, PresetProblem>,
) -> Option<Action> {
    let starting = StartingPreset {
        last: Ok(Some(file(name).path)),
        preset: Some(preset),
    };
    state.handle(Event::StartingPresetRead(id, starting))
}

/// Chooses this preset in the selector, and gives what reading it gives.
fn pick(
    state: &mut State,
    id: PhotoId,
    name: &str,
    preset: Result<CheckedPreset, PresetProblem>,
) -> Result<(), String> {
    let path = file(name).path;
    match state.handle(Event::PresetPicked(PresetItem::File(file(name)))) {
        Some(Action::ReadPreset(asked, read)) if asked == id && read == path => {}
        other => return Err(format!("{other:?}")),
    }
    assert!(state.handle(Event::PresetRead(id, path, preset)).is_none());
    Ok(())
}

/// Chooses this preset in the dialog of "Apply Preset…", and gives what reading it gives.
pub(super) fn apply(
    state: &mut State,
    id: PhotoId,
    name: &str,
    preset: Result<CheckedPreset, PresetProblem>,
) -> Result<(), String> {
    let path = file(name).path;
    let asked = state.handle(Event::PresetAsked);
    if !matches!(asked, Some(Action::ChoosePreset(asked, true)) if asked == id) {
        return Err(format!("{asked:?}"));
    }
    match state.handle(Event::PresetChosen(id, Some(path.clone()))) {
        Some(Action::ReadPreset(asked, read)) if asked == id && read == path => {}
        other => return Err(format!("{other:?}")),
    }
    assert!(state.handle(Event::PresetRead(id, path, preset)).is_none());
    Ok(())
}

/// What the selector shows.
fn chosen(state: &State) -> Option<String> {
    Some(state.opening_panel()?.preset.to_string())
}

/// The stops of the only edit, if that is an exposure.
fn stops(state: &PhotoState) -> Option<f32> {
    match state.chain.edits.as_slice() {
        [
            Edit {
                kind: EditKind::Exposure(exposure),
                ..
            },
        ] => Some(exposure.stops()),
        _ => None,
    }
}

/// The state that the open photo is shown with.
fn photo_state(state: &State) -> Option<&PhotoState> {
    Some(state.photo.as_ref()?.file.state())
}

/// What is to be remembered as the last preset used, if anything, by the name of its file.
fn remembered(state: &mut State) -> Option<Option<String>> {
    let found = due(state).into_iter().find_map(|action| match action {
        Action::RememberPreset(preset) => Some(preset.map(|path| name(&path))),
        _ => None,
    });
    if found.is_some() {
        state.handle(Event::PresetRemembered(Ok(())));
    }
    found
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
    Ok((state, id))
}

#[test]
fn test_raw_file_opens_with_the_last_preset_used() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open_raw(&mut state, None)?;
    // Until it was read, nothing can begin.
    assert!(state.opening_panel().is_some_and(|panel| !panel.can_start));
    assert!(state.handle(Event::StartProject).is_none());
    assert!(
        state
            .handle(Event::PresetPicked(PresetItem::None))
            .is_none()
    );
    assert!(
        due(&mut state)
            .iter()
            .any(|one| matches!(one, Action::ListPresets))
    );
    // The first image already has the preset.
    let action = start_with(&mut state, id, "soft", Ok(preset("soft", 1.0)?));
    let (_, work) = developing(action)?;
    assert_eq!(work.look, Look::from(&preset("soft", 1.0)?.state));
    assert_eq!(chosen(&state).as_deref(), Some("soft"));
    assert!(state.warnings().is_empty() && state.opening_panel().is_some_and(|p| p.can_start));
    // Only looking at it is no use of the preset. The next photo opens with the same.
    assert_eq!(remembered(&mut state), None);
    open_raw(&mut state, Some(Some("soft")))?;
    Ok(())
}

#[test]
fn test_raw_file_opens_without_a_preset_that_cannot_be_used() -> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open_raw(&mut state, None)?;
    let action = start_with(&mut state, id, "soft", Err(PresetProblem::Gone));
    let (_, work) = developing(action)?;
    assert_eq!(work.look, Look::from(&PhotoState::starting(0.72)));
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    assert_eq!(
        state.warnings(),
        ["No preset is used, as the file of the last one is gone: soft.toml."]
    );
    let id = open_raw(&mut state, Some(Some("soft")))?;
    let unusable = Err(PresetProblem::Unusable("it is too large".to_owned()));
    developing(start_with(&mut state, id, "soft", unusable))?;
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    let error = state.error().ok_or("no error")?;
    assert_eq!(
        (error.failure, error.file.as_str(), error.problem.as_str()),
        (Failure::UsingPreset, "soft.toml", "It is too large.")
    );
    Ok(())
}

#[test]
fn test_raw_file_opens_without_a_preset_if_the_settings_are_damaged()
-> Result<(), Box<dyn StdError>> {
    let mut state = State::new();
    let id = open_raw(&mut state, None)?;
    let starting = StartingPreset {
        last: Err("line 1: wrong".to_owned()),
        preset: None,
    };
    developing(state.handle(Event::StartingPresetRead(id, starting)))?;
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    let warning = "No preset is used, as Cahun's settings cannot be read: line 1: wrong.";
    assert_eq!(state.warnings(), [warning]);
    // That is said once. Nothing replaces the file until a choice is used.
    assert_eq!(remembered(&mut state), None);
    open_raw(&mut state, Some(None))?;
    assert!(state.warnings().is_empty());
    Ok(())
}

#[test]
fn test_raw_file_waits_for_what_to_do_about_mistakes() -> Result<(), Box<dyn StdError>> {
    for (answer, shown, expected) in [
        (Event::FaultsSkipped(true), "soft", Some(1.0)),
        (Event::FaultsSkipped(false), "None", None),
        (Event::Escaped, "None", None),
    ] {
        let mut state = State::new();
        let id = open_raw(&mut state, None)?;
        assert!(start_with(&mut state, id, "soft", Ok(faulty("soft", 1.0)?)).is_none());
        let question = state.preset_question().ok_or("no question")?;
        assert_eq!(question.file, "soft.toml");
        assert_eq!(question.mistakes, ["line 3: wrong"]);
        assert!(state.handle(Event::StartProject).is_none() && !state.can_export());
        let (_, work) = developing(state.handle(answer))?;
        assert!(state.preset_question().is_none());
        assert_eq!(chosen(&state).as_deref(), Some(shown));
        assert_eq!(photo_state(&state).and_then(stops), expected);
        assert_eq!(work.look, Look::from(photo_state(&state).ok_or("none")?));
    }
    // The photo can be closed instead.
    let mut state = State::new();
    let id = open_raw(&mut state, None)?;
    start_with(&mut state, id, "soft", Ok(faulty("soft", 1.0)?));
    state.handle(Event::Close);
    assert!(state.preset_question().is_none() && matches!(state.content(), Content::Empty));
    Ok(())
}

#[test]
fn test_pick_redraws_at_once_and_is_no_use_of_the_preset() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    pick(&mut state, id, "soft", Ok(preset("soft", 1.0)?))?;
    assert_eq!(chosen(&state).as_deref(), Some("soft"));
    let expected = preset("soft", 1.0)?.state;
    assert_eq!(photo_state(&state), Some(&expected));
    let actions = due(&mut state);
    let [Action::MakeExact(_, _, work, _)] = actions.as_slice() else {
        return Err(format!("{actions:?}").into());
    };
    assert_eq!(work.look, Look::from(&expected));
    // Another replaces it whole, and so does none.
    pick(&mut state, id, "hard", Ok(preset("hard", 2.0)?))?;
    assert_eq!(photo_state(&state).and_then(stops), Some(2.0));
    assert!(
        state
            .handle(Event::PresetPicked(PresetItem::None))
            .is_none()
    );
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    assert_eq!(photo_state(&state), Some(&PhotoState::starting(0.72)));
    assert_eq!(remembered(&mut state), None);
    Ok(())
}

#[test]
fn test_pick_of_a_preset_not_used_goes_back_to_the_last_choice() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    pick(&mut state, id, "soft", Ok(preset("soft", 1.0)?))?;
    let before = photo_state(&state).cloned();
    for answer in [Event::FaultsSkipped(false), Event::Escaped] {
        pick(&mut state, id, "bad", Ok(faulty("bad", 3.0)?))?;
        // Nothing has changed while the question is there either.
        assert_eq!(chosen(&state).as_deref(), Some("soft"));
        assert!(state.preset_question().is_some());
        assert!(state.handle(answer).is_none());
        assert!(state.preset_question().is_none());
        assert_eq!(chosen(&state).as_deref(), Some("soft"));
        assert_eq!(photo_state(&state).cloned(), before);
    }
    for problem in [
        PresetProblem::Gone,
        PresetProblem::Unusable("not valid TOML".to_owned()),
    ] {
        pick(&mut state, id, "bad", Err(problem))?;
        assert!(
            state
                .error()
                .is_some_and(|error| error.failure == Failure::UsingPreset)
        );
        assert_eq!(chosen(&state).as_deref(), Some("soft"));
        assert_eq!(photo_state(&state).cloned(), before);
    }
    pick(&mut state, id, "bad", Ok(faulty("bad", 3.0)?))?;
    assert!(state.error().is_none());
    assert!(state.handle(Event::FaultsSkipped(true)).is_none());
    assert_eq!(chosen(&state).as_deref(), Some("bad"));
    assert_eq!(photo_state(&state).and_then(stops), Some(3.0));
    Ok(())
}

#[test]
fn test_pick_ignores_what_was_read_too_late() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    let item = PresetItem::File(file("soft"));
    state.handle(Event::PresetPicked(item));
    // For another photo, for another file, and after the one that was asked for.
    let read = |id, name: &str| -> Result<Event, Box<dyn StdError>> {
        let path = file(name).path;
        Ok(Event::PresetRead(id, path, Ok(preset(name, 1.0)?)))
    };
    state.handle(read(PhotoId(99), "soft")?);
    state.handle(read(id, "other")?);
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    state.handle(read(id, "soft")?);
    assert_eq!(chosen(&state).as_deref(), Some("soft"));
    state.handle(Event::PresetPicked(PresetItem::None));
    state.handle(read(id, "soft")?);
    assert_eq!(chosen(&state).as_deref(), Some("None"));
    Ok(())
}

#[test]
fn test_choose_a_file_takes_a_preset_from_anywhere() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_photo()?;
    let asked = state.handle(Event::PresetPicked(PresetItem::ChooseFile));
    assert!(matches!(asked, Some(Action::ChoosePreset(asked, false)) if asked == id));
    // While the dialog is there, nothing else goes on.
    assert!(state.handle(Event::StartProject).is_none() && !state.can_export());
    let other = Event::PresetPicked(PresetItem::File(file("soft")));
    assert!(state.handle(other).is_none());
    assert!(state.handle(Event::PresetChosen(id, None)).is_none());
    assert_eq!(chosen(&state).as_deref(), Some("None"));

    state.handle(Event::PresetPicked(PresetItem::ChooseFile));
    let path = PathBuf::from("desk/look");
    state.handle(Event::PresetChosen(id, Some(path.clone())));
    let elsewhere = CheckedPreset {
        file: PresetFile {
            path: path.clone(),
            name: "look (in desk)".to_owned(),
        },
        ..preset("", 1.0)?
    };
    state.handle(Event::PresetRead(id, path, Ok(elsewhere)));
    let panel = state.opening_panel().ok_or("no panel")?;
    assert_eq!(panel.preset.to_string(), "look (in desk)");
    assert!(panel.presets.contains(&panel.preset));
    Ok(())
}

#[test]
fn test_starting_a_project_uses_the_choice_and_remembers_it() -> Result<(), Box<dyn StdError>> {
    for choice in [Some("soft"), None] {
        let (mut state, id) = with_photo()?;
        pick(&mut state, id, "soft", Ok(preset("soft", 1.0)?))?;
        if choice.is_none() {
            state.handle(Event::PresetPicked(PresetItem::None));
        }
        let expected = photo_state(&state).cloned();
        let started = state.handle(Event::StartProject);
        assert!(
            matches!(&started, Some(Action::Start(_, _, start, None)) if Some(start) == expected.as_ref())
        );
        // No choice reaches the project that is being started.
        let other = Event::PresetPicked(PresetItem::File(file("hard")));
        assert!(state.handle(other).is_none());
        // It counts once there is a project.
        assert_eq!(remembered(&mut state), None);
        let failed = Err(StartError::Other("damaged".to_owned()));
        state.handle(Event::Started(id, failed));
        assert_eq!(remembered(&mut state), None);
        state.handle(Event::StartProject);
        state.handle(Event::Started(id, Ok(Arc::new(NoProject("a.cahun")))));
        let expected = choice.map(|name| format!("{name}.toml"));
        assert_eq!(remembered(&mut state), Some(expected));
        open_raw(&mut state, Some(choice))?;
    }
    Ok(())
}

#[test]
fn test_exporting_a_raw_file_remembers_the_choice_it_was_made_with() -> Result<(), Box<dyn StdError>>
{
    let export = |state: &mut State, id| -> Result<Export, String> {
        state.handle(Event::ExportAsked);
        state.handle(Event::ExportPlaceAsked);
        let place = ChosenPlace {
            path: "out.tif".into(),
            replaces: None,
        };
        match state.handle(Event::ExportPlaceChosen(id, Some(place))) {
            Some(Action::Export(_, _, export)) => Ok(export),
            other => Err(format!("{other:?}")),
        }
    };
    let (mut state, id) = with_photo()?;
    pick(&mut state, id, "soft", Ok(preset("soft", 1.0)?))?;
    let work = export(&mut state, id)?;
    assert_eq!(work.state, preset("soft", 1.0)?.state);
    // What is tried meanwhile is not in the file.
    pick(&mut state, id, "hard", Ok(preset("hard", 2.0)?))?;
    assert_eq!(remembered(&mut state), None);
    state.handle(Event::Exported(id, Ok(())));
    assert_eq!(remembered(&mut state), Some(Some("soft.toml".to_owned())));
    // One that fails or is canceled gives no file.
    for cancel in [true, false] {
        export(&mut state, id)?;
        if cancel {
            state.handle(Event::ExportCancelled);
        }
        state.handle(Event::Exported(id, Err("no room".to_owned())));
        assert_eq!(remembered(&mut state), None);
    }
    state.handle(Event::PresetPicked(PresetItem::None));
    export(&mut state, id)?;
    state.handle(Event::Exported(id, Ok(())));
    assert_eq!(remembered(&mut state), Some(None));
    // That of a project says nothing about a preset.
    let (mut state, id) = with_project()?;
    export(&mut state, id)?;
    state.handle(Event::Exported(id, Ok(())));
    assert_eq!(remembered(&mut state), None);
    Ok(())
}

#[test]
fn test_apply_is_one_undo_step_without_the_export_settings() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let before = photo_state(&state).cloned().ok_or("no photo")?;
    let preset = preset("soft", 1.0)?;
    apply(&mut state, id, "soft", Ok(preset.clone()))?;
    assert_eq!(photo_state(&state), Some(&preset.state));
    let actions = due(&mut state);
    let saves = actions.iter().filter_map(|action| match action {
        Action::Save(_, save) => Some(&save.state),
        _ => None,
    });
    assert_eq!(saves.collect::<Vec<_>>(), [&preset.state]);
    let used = Some(file("soft").path);
    assert!(
        actions
            .iter()
            .any(|action| matches!(action, Action::RememberPreset(last) if *last == used))
    );
    state.handle(Event::Undo);
    let undone = PhotoState {
        export: preset.state.export,
        ..before
    };
    assert_eq!(photo_state(&state), Some(&undone));
    assert!(!state.editing().ok_or("no project")?.can_undo());
    state.handle(Event::Redo);
    assert_eq!(photo_state(&state), Some(&preset.state));
    Ok(())
}

#[test]
fn test_apply_of_other_export_settings_alone_is_no_undo_step() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let mut same = preset("soft", 1.0)?;
    same.state = PhotoState {
        export: same.state.export,
        ..photo_state(&state).cloned().ok_or("no photo")?
    };
    apply(&mut state, id, "soft", Ok(same.clone()))?;
    assert_eq!(photo_state(&state), Some(&same.state));
    assert!(!state.editing().ok_or("no project")?.can_undo());
    let is_saved = due(&mut state)
        .iter()
        .any(|action| matches!(action, Action::Save(_, save) if save.state == same.state));
    assert!(is_saved);
    Ok(())
}

#[test]
fn test_apply_not_used_changes_nothing_in_a_project() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let before = photo_state(&state).cloned();
    apply(&mut state, id, "bad", Ok(faulty("bad", 3.0)?))?;
    // Until that is answered, nothing else changes the chain.
    state.handle(Event::EditRemoved);
    assert!(state.handle(Event::PresetAsked).is_none() && !state.can_export());
    state.handle(Event::FaultsSkipped(false));
    apply(
        &mut state,
        id,
        "bad",
        Err(PresetProblem::Unusable("no".to_owned())),
    )?;
    state.handle(Event::PresetAsked);
    state.handle(Event::PresetChosen(id, None));
    assert_eq!(photo_state(&state).cloned(), before);
    assert!(!state.editing().ok_or("no project")?.can_undo());
    let actions = due(&mut state);
    assert!(actions.is_empty(), "{actions:?}");

    apply(&mut state, id, "bad", Ok(faulty("bad", 3.0)?))?;
    state.handle(Event::FaultsSkipped(true));
    assert_eq!(photo_state(&state).and_then(stops), Some(3.0));
    assert_eq!(remembered(&mut state), Some(Some("bad.toml".to_owned())));
    Ok(())
}

#[test]
fn test_apply_leaves_nothing_of_what_was_under_way() -> Result<(), Box<dyn StdError>> {
    // A slider that is held is let go first, as a change of its own.
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    apply(&mut state, id, "soft", Ok(preset("soft", 2.0)?))?;
    assert!(!state.editing().ok_or("no project")?.is_moving());
    state.handle(Event::Undo);
    assert_eq!(exposure(&state), Some(1.0));
    state.handle(Event::Undo);
    assert_eq!(exposure(&state), Some(0.0));

    // A point of a curve, where the preset has another curve at the same place, and then none at all.
    let (mut state, id) = with_project()?;
    state.handle(Event::EditRemoved);
    let editing = state.editing().ok_or("no project")?;
    let at = editing.curve().ok_or("no curve")?.points()[1].at;
    state.handle(Event::CurvePressed(place(at)));
    let editing = state.editing().ok_or("no project")?;
    assert!(editing.point().is_some() && editing.is_holding_curve());
    let mut curve = preset("curve", 0.0)?;
    curve.state.chain.edits = vec![Edit::new(EditKind::ToneCurve(ToneCurve::default()))];
    apply(&mut state, id, "curve", Ok(curve))?;
    let editing = state.editing().ok_or("no project")?;
    assert_eq!((editing.point(), editing.is_holding_curve()), (None, false));
    let mut empty = preset("empty", 0.0)?;
    empty.state.chain.edits.clear();
    apply(&mut state, id, "empty", Ok(empty.clone()))?;
    let selected = |state: &State| state.editing().map(Editing::selected);
    assert_eq!(selected(&state), Some(Step::SensorStage));
    // The picker, although the sensor stage stays selected.
    state.handle(Event::PickerToggled);
    empty.state.sensor_stage.noise_reduction = NoiseReduction::new(1, 0.5)?;
    apply(&mut state, id, "empty", Ok(empty))?;
    let editing = state.editing().ok_or("no project")?;
    assert!(editing.picker().is_none());
    // Each undo selects a step that is there.
    while state.editing().ok_or("no project")?.can_undo() {
        state.handle(Event::Undo);
        let editing = state.editing().ok_or("no project")?;
        let is_there = editing.selected() == Step::SensorStage || editing.selected_edit().is_some();
        assert!(is_there);
    }
    Ok(())
}

#[test]
fn test_apply_during_an_export_and_a_save_reaches_only_the_project() -> Result<(), Box<dyn StdError>>
{
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::AdjustmentFinished);
    // The save is running from now on.
    assert!(
        due(&mut state)
            .iter()
            .any(|one| matches!(one, Action::Save(..)))
    );
    state.handle(Event::ExportAsked);
    // The panel has settings of its own, so it has to be closed first.
    assert!(!state.can_apply_preset() && state.handle(Event::PresetAsked).is_none());
    state.handle(Event::ExportPlaceAsked);
    let place = ChosenPlace {
        path: "out.jpg".into(),
        replaces: None,
    };
    let export = match state.handle(Event::ExportPlaceChosen(id, Some(place))) {
        Some(Action::Export(_, _, export)) => export,
        other => return Err(format!("{other:?}").into()),
    };
    let before = photo_state(&state).cloned().ok_or("no photo")?;
    apply(&mut state, id, "soft", Ok(preset("soft", 2.0)?))?;
    assert_eq!(export.state, before);
    let is_save = |action: &Action| matches!(action, Action::Save(..));
    assert!(!due(&mut state).iter().any(is_save));
    state.handle(Event::Saved(id, Ok(None)));
    assert!(due(&mut state).iter().any(is_save));
    Ok(())
}

#[test]
fn test_apply_waits_for_the_question_about_a_failed_save() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    state.handle(Event::NumberMoved(Number::Exposure, 3.0));
    state.handle(Event::AdjustmentFinished);
    due(&mut state);
    state.handle(Event::PresetAsked);
    state.handle(Event::PresetChosen(id, Some(file("soft").path)));
    // The save fails while the preset is being read.
    state.handle(Event::Saved(id, Err(SaveError::Changed)));
    assert!(state.question().is_some());
    let before = photo_state(&state).cloned();
    let read = Ok(preset("soft", 2.0)?);
    state.handle(Event::PresetRead(id, file("soft").path, read));
    assert_eq!(photo_state(&state).cloned(), before);
    let warnings = state.warnings();
    assert!(
        warnings
            .iter()
            .any(|one| one.contains("was not applied") && one.contains("soft.toml")),
        "{warnings:?}"
    );
    assert!(!state.can_apply_preset());
    state.handle(Event::QuestionCancelled);
    assert!(state.can_apply_preset());
    assert_eq!(remembered(&mut state), None);
    Ok(())
}

#[test]
fn test_fallbacks_of_a_preset_appear_in_the_bar() -> Result<(), Box<dyn StdError>> {
    let mut other_sensor = preset("x-trans", 1.0)?;
    other_sensor.state.sensor_stage.demosaicing = Some(Demosaicing::Markesteijn1);
    other_sensor.state.sensor_stage.noise_reduction = NoiseReduction::new(1, 0.5)?;
    let draw = |state: &mut State| -> Result<(), Box<dyn StdError>> {
        for action in due(state) {
            if let Action::MakeExact(id, ticket, work, _) = action {
                let done = finished(work, 600, 400);
                state.handle(Event::ExactMade(id, ticket, done));
            }
        }
        Ok(())
    };
    let is_method = |warning: &String| warning.contains("\"markesteijn\" is only for X-Trans");
    let is_noise = |warning: &String| warning.contains("noise reduction was left out");
    for is_project in [false, true] {
        let (mut state, id) = if is_project {
            with_project()?
        } else {
            with_photo()?
        };
        let give = if is_project { apply } else { pick };
        // Both the method and the steps, although the user has dismissed a warning about one of the steps.
        state.handle(Event::WarningsDismissed);
        give(&mut state, id, "x-trans", Ok(other_sensor.clone()))?;
        assert!(state.warnings().is_empty());
        draw(&mut state)?;
        let warnings = state.warnings();
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings.iter().any(is_method) && warnings.iter().any(is_noise));
        // A preset without them takes them back. One with the same sensor stage says the same at once.
        state.handle(Event::WarningsDismissed);
        give(&mut state, id, "x-trans", Ok(other_sensor.clone()))?;
        assert_eq!(state.warnings(), warnings);
        give(&mut state, id, "soft", Ok(preset("soft", 1.0)?))?;
        draw(&mut state)?;
        assert_eq!(state.warnings(), [WARNING]);
    }
    Ok(())
}

#[test]
fn test_quitting_waits_until_the_last_preset_is_remembered() -> Result<(), Box<dyn StdError>> {
    for result in [Ok(()), Err("no room".to_owned())] {
        let (mut state, id) = with_photo()?;
        state.handle(Event::StartProject);
        assert!(state.handle(Event::QuitAsked).is_none());
        let project = Arc::new(NoProject("a.cahun"));
        assert!(state.handle(Event::Started(id, Ok(project))).is_none());
        let actions = due(&mut state);
        assert!(
            actions
                .iter()
                .any(|action| matches!(action, Action::RememberPreset(None)))
        );
        // Even without room for it.
        let action = state.handle(Event::PresetRemembered(result));
        assert!(
            matches!(action, Some(Action::AnswerQuit(true))),
            "{action:?}"
        );
    }
    // Closing the photo does not stop it.
    let (mut state, id) = with_photo()?;
    state.handle(Event::StartProject);
    state.handle(Event::Close);
    state.handle(Event::Started(id, Ok(Arc::new(NoProject("a.cahun")))));
    assert!(matches!(state.content(), Content::Empty));
    let actions = due(&mut state);
    assert!(
        matches!(actions.as_slice(), [Action::RememberPreset(None)]),
        "{actions:?}"
    );
    let problem = Err("no room".to_owned());
    state.handle(Event::PresetRemembered(problem));
    assert_eq!(
        state.warnings(),
        ["The last preset used could not be remembered: no room."]
    );
    Ok(())
}

#[test]
fn test_presets_folder_is_read_again_when_the_selector_opens() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_photo()?;
    let words = |state: &State| -> Option<Vec<String>> {
        let panel = state.opening_panel()?;
        Some(panel.presets.iter().map(ToString::to_string).collect())
    };
    assert_eq!(words(&state).ok_or("no panel")?, ["None", "Choose a file…"]);
    state.handle(Event::PresetsOpened);
    assert!(matches!(due(&mut state).as_slice(), [Action::ListPresets]));
    let list = PresetList {
        files: vec![file("soft")],
        is_cut: false,
    };
    state.handle(Event::PresetsListed(Ok(list)));
    let expected = ["None", "soft", "Choose a file…"];
    assert_eq!(words(&state).ok_or("no panel")?, expected);
    // The folder can be shown with or without a photo.
    assert!(matches!(
        State::new().handle(Event::PresetsFolderAsked),
        Some(Action::ShowPresetsFolder)
    ));
    state.handle(Event::PresetsFolderShown(Err("no access".to_owned())));
    assert!(
        state
            .error()
            .is_some_and(|error| error.failure == Failure::ShowingPresets)
    );
    Ok(())
}
