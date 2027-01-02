//! The controls of the sensor stage in the window: white balance and its picker, hot pixels and noise reduction.

use editor_core::PickError;
use editor_core::develop::WhiteBalanceSetting;

use super::*;

/// A window of 6 x 6 physical pixels with a project open, which has this photo and the sensor stage selected.
fn with_sensor(sensor: Arc<SensorValues>) -> Result<(State, PhotoId), Box<dyn StdError>> {
    let mut state = State::new();
    state.handle(Event::Room(6.0, 6.0));
    let id = open(&mut state, "a.cahun")?;
    let photo = Opened {
        sensor,
        ..project_photo("a.cahun", PhotoState::starting(0.72))?
    };
    let (_, work) = developing(state.handle(Event::Read(id, Ok(photo))))?;
    state.handle(Event::Developed(id, finished(work, 12, 8)));
    assert!(reduce(&mut state)?.is_empty());
    state.handle(Event::StripPressed(20.0));
    state.handle(Event::StripReleased(None));
    assert_eq!(
        state.editing().map(Editing::selected),
        Some(Step::SensorStage)
    );
    Ok((state, id))
}

/// The same with the tiny photo, but of something gray in daylight.
fn with_project() -> Result<(State, PhotoId), Box<dyn StdError>> {
    let plain = sensor()?;
    let calibration = *plain.calibration();
    let values = (0..plain.values().len()).map(|at| {
        let color = calibration
            .layout
            .color(at / plain.width(), at % plain.width());
        match color {
            FilterColor::Red => 84,
            FilterColor::Green => 200,
            FilterColor::Blue => 106,
        }
    });
    let sensor = SensorValues::new(values.collect(), plain.width(), plain.crop(), calibration)?;
    with_sensor(Arc::new(sensor))
}

/// The tiny photo from an X-Trans sensor. It has no noise at all, so that cannot be measured.
fn x_trans() -> Result<Arc<SensorValues>, Box<dyn StdError>> {
    let tile = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"];
    let mut colors = [[FilterColor::Green; TILE]; TILE];
    for (colors, letters) in colors.iter_mut().zip(tile) {
        for (color, letter) in colors.iter_mut().zip(letters.chars()) {
            match letter {
                'R' => *color = FilterColor::Red,
                'B' => *color = FilterColor::Blue,
                _ => {}
            }
        }
    }
    let sensor = sensor()?;
    let calibration = Calibration {
        layout: FilterLayout::new(colors)?,
        ..*sensor.calibration()
    };
    let values = sensor.values().to_vec();
    Ok(Arc::new(SensorValues::new(
        values,
        sensor.width(),
        sensor.crop(),
        calibration,
    )?))
}

fn white_balance(state: &State) -> Option<WhiteBalanceSetting> {
    Some(state.editing()?.state().sensor_stage.white_balance)
}

fn is_picking(state: &State) -> bool {
    matches!(state.content(), Content::Photo(photo) if photo.is_picking)
}

/// How many saves are due until none is.
fn save_all(state: &mut State, id: PhotoId) -> usize {
    let mut saves = 0;
    while due(state)
        .iter()
        .any(|action| matches!(action, Action::Save(..)))
    {
        saves += 1;
        state.handle(Event::Saved(id, Ok(None)));
    }
    saves
}

/// Makes every preview that is due, and gives how many were quick and how many exact.
fn draw_all(state: &mut State) -> Result<(usize, usize), Box<dyn StdError>> {
    let (mut quick, mut exact) = (0, 0);
    loop {
        let actions = due(state);
        if actions.is_empty() {
            return Ok((quick, exact));
        }
        for action in actions {
            match action {
                Action::MakeQuick(id, ticket, work) => {
                    quick += 1;
                    let done = work.run(&Workers::all())?;
                    state.handle(Event::QuickMade(id, ticket, Some(done), Instant::now()));
                }
                Action::MakeExact(id, ticket, work, _) => {
                    exact += 1;
                    let done = finished(work, 12, 8);
                    state.handle(Event::ExactMade(id, ticket, done));
                }
                Action::MakeLeft(id, ticket, work, _) => {
                    let done = work.run(&Workers::all())?;
                    state.handle(Event::LeftMade(id, ticket, Some(done)));
                }
                Action::Save(id, _) => {
                    state.handle(Event::Saved(id, Ok(None)));
                }
                other => return Err(format!("{other:?}").into()),
            }
        }
    }
}

#[test]
fn test_picker_sets_the_white_balance_as_one_change() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    // Without the picker, a place means nothing.
    state.handle(Event::PlacePicked((3, 3)));
    assert_eq!(white_balance(&state), Some(WhiteBalanceSetting::AsShot));
    state.handle(Event::PickerToggled);
    assert!(is_picking(&state));
    assert_eq!(save_all(&mut state, id), 0);
    state.handle(Event::PlacePicked((3, 3)));
    assert!(!is_picking(&state));
    let picked = white_balance(&state);
    assert!(matches!(picked, Some(WhiteBalanceSetting::Light(_))));
    assert_eq!(save_all(&mut state, id), 1);
    state.handle(Event::Undo);
    assert_eq!(white_balance(&state), Some(WhiteBalanceSetting::AsShot));
    assert!(!state.editing().ok_or("no project")?.can_undo());
    state.handle(Event::Redo);
    assert_eq!(white_balance(&state), picked);
    Ok(())
}

#[test]
fn test_picker_is_put_away_without_changing_anything() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let ways: [fn(&mut State); 4] = [
        |state| {
            state.handle(Event::PickerToggled);
        },
        |state| {
            state.handle(Event::Escaped);
        },
        // Selecting an edit in the strip, which also takes hold of it.
        |state| {
            state.handle(Event::StripPressed(160.0));
            state.handle(Event::StripReleased(None));
            state.handle(Event::StripPressed(20.0));
        },
        |state| {
            state.handle(Event::EditAdded(NewEdit::Exposure));
            state.handle(Event::Undo);
        },
    ];
    for put_away in ways {
        state.handle(Event::PickerToggled);
        assert!(is_picking(&state));
        put_away(&mut state);
        assert!(!is_picking(&state));
        state.handle(Event::PlacePicked((3, 3)));
        assert_eq!(white_balance(&state), Some(WhiteBalanceSetting::AsShot));
        save_all(&mut state, id);
    }
    // It is only for the sensor stage.
    state.handle(Event::StripPressed(160.0));
    state.handle(Event::PickerToggled);
    assert!(!is_picking(&state));
    Ok(())
}

#[test]
fn test_escape_closes_what_is_over_the_photo_before_the_picker() -> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    state.handle(Event::PickerToggled);
    state.handle(Event::NumberTyped(Number::Tint, "4".to_owned()));
    state.handle(Event::MenuToggled(Menu::Edit));
    state.handle(Event::Escaped);
    assert!(state.menu().is_none() && is_picking(&state));
    state.handle(Event::Escaped);
    assert!(!is_picking(&state));
    let typed = |state: &State| state.editing().map(|editing| editing.text(Number::Tint));
    assert_eq!(typed(&state).as_deref(), Some("4"));
    state.handle(Event::Escaped);
    assert_ne!(typed(&state).as_deref(), Some("4"));
    Ok(())
}

#[test]
fn test_place_that_gives_no_white_balance_leaves_it_and_the_picker() -> Result<(), Box<dyn StdError>>
{
    // A photo of nothing but blown highlights.
    let plain = sensor()?;
    let values = vec![1000; plain.values().len()];
    let crop = plain.crop();
    let blown = SensorValues::new(values, plain.width(), crop, *plain.calibration())?;
    let (mut state, id) = with_sensor(Arc::new(blown))?;
    state.handle(Event::PickerToggled);
    state.handle(Event::PlacePicked((3, 3)));
    let picker = state.editing().and_then(Editing::picker);
    let problem = picker.and_then(|picker| picker.problem);
    assert_eq!(problem, Some(PickError::BlownOut));
    assert_eq!(white_balance(&state), Some(WhiteBalanceSetting::AsShot));
    assert_eq!(save_all(&mut state, id), 0);
    // Taken up again, it has forgotten that.
    state.handle(Event::PickerToggled);
    state.handle(Event::PickerToggled);
    let picker = state.editing().and_then(Editing::picker);
    assert!(picker.is_some_and(|picker| picker.problem.is_none()));
    Ok(())
}

#[test]
fn test_noise_reduction_shows_a_sign_until_the_newest_amount_is_drawn()
-> Result<(), Box<dyn StdError>> {
    let (mut state, _) = with_project()?;
    assert!(!state.is_working());
    state.handle(Event::NumberMoved(Number::NoiseReduction, 30.0));
    let actions = due(&mut state);
    assert!(state.is_working());
    let [Action::MakeQuick(id, ticket, work)] = actions.as_slice() else {
        return Err(format!("{actions:?}").into());
    };
    assert!(!work.is_half);
    state.handle(Event::NumberMoved(Number::NoiseReduction, 60.0));
    let done = work.clone().run(&Workers::all())?;
    state.handle(Event::QuickMade(*id, *ticket, Some(done), Instant::now()));
    // That one is shown, but there is a newer amount.
    let next = due(&mut state);
    assert!(state.is_working());
    let [Action::MakeQuick(id, ticket, work)] = next.as_slice() else {
        return Err(format!("{next:?}").into());
    };
    let done = work.clone().run(&Workers::all())?;
    state.handle(Event::QuickMade(*id, *ticket, Some(done), Instant::now()));
    due(&mut state);
    assert!(!state.is_working());
    Ok(())
}

#[test]
fn test_hot_pixel_switch_is_one_change_with_an_exact_preview_only() -> Result<(), Box<dyn StdError>>
{
    let (mut state, _) = with_project()?;
    let is_on = |state: &State| {
        let editing = state.editing();
        editing.map(|editing| editing.state().sensor_stage.hot_pixel_fix.enabled())
    };
    assert_eq!(is_on(&state), Some(true));
    state.handle(Event::HotPixelsFixed(false));
    assert_eq!(is_on(&state), Some(false));
    let actions = due(&mut state);
    assert!(
        matches!(
            actions.as_slice(),
            [Action::Save(..), Action::MakeExact(..)]
        ),
        "{actions:?}"
    );
    assert!(state.is_working());
    state.handle(Event::Undo);
    assert_eq!(is_on(&state), Some(true));
    due(&mut state);
    assert!(!state.is_working());
    Ok(())
}

#[test]
fn test_note_says_why_steps_that_need_the_noise_have_no_effect() -> Result<(), Box<dyn StdError>> {
    for (sensor, start) in [
        (sensor()?, "This photo's sensor is not an X-Trans one"),
        (x_trans()?, "The noise in this photo cannot be measured"),
    ] {
        let (mut state, _) = with_sensor(sensor)?;
        let note = state.noise_note().ok_or("no note")?;
        assert!(note.starts_with(start), "{note}");
        let [warning] = &state.warnings()[..] else {
            return Err("not one warning".into());
        };
        assert!(warning.ends_with("so hot pixels were not fixed."));
        // The bar keeps to one line, whichever steps are on.
        state.handle(Event::NumberMoved(Number::NoiseReduction, 50.0));
        state.handle(Event::AdjustmentFinished);
        draw_all(&mut state)?;
        let [warning] = &state.warnings()[..] else {
            return Err("not one warning".into());
        };
        assert!(warning.ends_with("not fixed and noise reduction was left out."));
        // Once dismissed, it does not come back while the user works. The note stays.
        state.handle(Event::WarningsDismissed);
        state.handle(Event::HotPixelsFixed(false));
        draw_all(&mut state)?;
        assert!(state.warnings().is_empty());
        assert_eq!(state.noise_note(), Some(note));
        // With nothing left out, there is nothing to say.
        state.handle(Event::NumberMoved(Number::NoiseReduction, 0.0));
        state.handle(Event::AdjustmentFinished);
        draw_all(&mut state)?;
        assert!(state.warnings().is_empty() && state.noise_note().is_none());
    }
    Ok(())
}

#[test]
fn test_as_shot_survives_everything_but_a_change() -> Result<(), Box<dyn StdError>> {
    let (mut state, id) = with_project()?;
    let before = state.editing().ok_or("no project")?.state().clone();
    let text = |state: &State, number| state.editing().map(|editing| editing.text(number));
    for number in [Number::Temperature, Number::Tint] {
        let shown = text(&state, number).ok_or("no text")?;
        assert!(shown.parse::<f32>().is_ok(), "{shown}");
        // Entering what the field shows is no change, and neither is a wrong number.
        for (typed, end) in [
            (shown.clone(), Event::NumberEntered),
            (shown, Event::Save),
            ("1e9".to_owned(), Event::NumberEntered),
            ("3000".to_owned(), Event::Escaped),
            ("30".to_owned(), Event::Undo),
        ] {
            state.handle(Event::NumberTyped(number, typed));
            state.handle(end);
            assert_eq!(save_all(&mut state, id), 0);
        }
    }
    state.handle(Event::AdjustmentFinished);
    state.handle(Event::AsShotChosen);
    assert_eq!(save_all(&mut state, id), 0);
    // Through other numbers and back, by the button and by undoing.
    for back in [Event::AsShotChosen, Event::Undo] {
        state.handle(Event::NumberMoved(Number::Temperature, -200.0));
        state.handle(Event::AdjustmentFinished);
        assert_ne!(state.editing().ok_or("no project")?.state(), &before);
        draw_all(&mut state)?;
        state.handle(back);
        assert_eq!(state.editing().ok_or("no project")?.state(), &before);
        draw_all(&mut state)?;
    }
    let developed = state
        .photo
        .as_ref()
        .and_then(|photo| photo.developed.as_ref());
    let settings = developed.ok_or("not developed")?.stage.settings();
    assert_eq!(*settings, before.sensor_stage);
    Ok(())
}
