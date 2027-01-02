use std::error::Error;

use editor_core::edit::EditChain;
use editor_core::snapshot::Snapshots;

use super::*;
use crate::project::tests::{project, write};
use crate::project::{Project, read_project};
use crate::state::tests::changed;

type Outcome = Result<(), Box<dyn Error>>;

const TIME: LocalTime = LocalTime {
    year: 2027,
    month: 1,
    day: 2,
    hour: 3,
    minute: 4,
    second: 5,
    offset: -210,
};

/// The made-up project with these snapshots.
fn with(snapshots: Snapshots) -> Result<Project, Box<dyn Error>> {
    Ok(Project {
        snapshots,
        ..project()?
    })
}

/// The snapshots of this project after it was written to a file and read again.
fn read_again(project: &Project) -> Result<Snapshots, Box<dyn Error>> {
    let folder = test_files::folder::TemporaryFolder::new()?;
    let path = folder.path().join("a.cahun");
    let content = write(project)?;
    std::fs::write(&path, &content)?;
    let read = read_project(&path)?;
    assert!(write(&read)? == content);
    Ok(read.snapshots)
}

/// What a file has for the snapshot with this number.
fn text_of(snapshots: &Snapshots, number: u16) -> Result<String, Box<dyn Error>> {
    let project = project()?;
    let layout = &project.sensor.calibration().layout;
    let snapshot = snapshots.get(number).ok_or("no such snapshot")?;
    Ok(content(snapshot, layout).into_owned())
}

#[test]
fn test_read_snapshot_gives_back_exactly_the_state_that_was_kept() -> Outcome {
    let project = project()?;
    let layout = &project.sensor.calibration().layout;
    let mut snapshots = Snapshots::default();
    // With skipped edits, a placed frame, a last guide and export settings that are no defaults.
    for state in [changed()?, State::starting(1.72)] {
        snapshots.add("kept", TIME, state);
    }
    let read = read_again(&with(snapshots.clone())?)?;
    assert_eq!(read.all().len(), 2);
    for (read, taken) in read.all().iter().zip(snapshots.all()) {
        assert_eq!((&*read.name, read.time), ("kept", TIME));
        let state = read_snapshot(read, layout)?;
        assert!(state.mistakes.is_empty());
        let state = state.state;
        let expected = read_snapshot(taken, layout)?.state;
        assert_eq!(write_state(&state, layout), write_state(&expected, layout));
        assert_eq!(
            (&state.chain, state.export),
            (&expected.chain, expected.export)
        );
        assert_eq!(state.last_guide, expected.last_guide);
    }
    Ok(())
}

#[test]
fn test_names_and_times_come_back_and_cannot_damage_the_file() -> Outcome {
    let all: String = ('\0'..='\u{2100}').chain(['\u{feff}', '😀']).collect();
    let long = "夜".repeat(100_000);
    let names = [
        "",
        "\"\"\"",
        "'''",
        "a\n[sensor_stage]\nwhite_balance = 1\n",
        "\\u0041",
        "# no comment",
        "\u{202e}oga",
        &all,
        &long,
    ];
    let mut snapshots = Snapshots::default();
    for (name, offset) in names
        .iter()
        .zip([0, 825, -720, 1, -1, 60, 1439, -1439, 330])
    {
        snapshots.add(name, LocalTime { offset, ..TIME }, State::default());
    }
    let mut read = read_again(&with(snapshots.clone())?)?;
    for (read, written) in read.all().iter().zip(snapshots.all()) {
        assert_eq!((&read.name, read.time), (&written.name, written.time));
    }
    // The same for names that are given later.
    for (number, name) in (1..).zip(names.iter().rev()) {
        read.rename(number, name);
    }
    let again = read_again(&with(read)?)?;
    let found: Vec<&str> = again.all().iter().map(|snapshot| &*snapshot.name).collect();
    assert_eq!(found, names.iter().rev().copied().collect::<Vec<_>>());
    Ok(())
}

#[test]
fn test_rename_changes_only_the_name_of_what_was_read() -> Outcome {
    for (written, rest) in [
        (
            "# kept\n\"name\" = '''a\nb''' # mine\ntime = 2027-01-02T03:04Z\n[later]\nx = 1\n",
            " # mine",
        ),
        (
            "\u{feff}time = 2027-01-02 03:04:05.25-03:30\r\nname=\"caf\u{e9}\"",
            "",
        ),
    ] {
        let snapshot = take_snapshot(3, written.to_owned())?;
        let old = snapshot.name.to_string();
        let mut snapshots = Snapshots::new(vec![snapshot]).ok_or("out of order")?;
        assert_eq!(text_of(&snapshots, 3)?, written);
        assert!(snapshots.rename(3, "b\""));
        let renamed = text_of(&snapshots, 3)?;
        assert!(renamed.contains(&format!("\"b\\\"\"{rest}")), "{renamed}");
        assert_eq!(&*take_snapshot(3, renamed)?.name, "b\"");
        // Its old name again gives the old text.
        assert!(snapshots.rename(3, &old));
        assert_eq!(text_of(&snapshots, 3)?, written);
    }
    Ok(())
}

#[test]
fn test_read_snapshot_lists_every_mistake() -> Outcome {
    let project = project()?;
    let layout = &project.sensor.calibration().layout;
    let snapshot = project.snapshots.get(1).ok_or("no snapshot")?;
    let checked = read_snapshot(snapshot, layout)?;
    // Without what is faulty, it can be used.
    assert_eq!(
        (&checked.state, &checked.updated),
        (&State::default(), &None)
    );
    let lines: Vec<usize> = checked
        .mistakes
        .iter()
        .map(|mistake| mistake.line)
        .collect();
    assert_eq!(lines, [6, 9]);
    // A name and a time alone keep the defaults.
    let empty = project.snapshots.get(7).ok_or("no snapshot")?;
    assert_eq!(read_snapshot(empty, layout)?, State::default().into());

    let header = "name = ''\ntime = 2027-01-02T03:04:05Z\n";
    let edits = "[[edit]]\ntype = \"exposure\"\n".repeat(1001);
    let many = take_snapshot(1, format!("{header}{edits}"))?;
    assert!(matches!(
        read_snapshot(&many, layout),
        Err(ProjectError::TooMuch(TOO_MANY_EDITS))
    ));
    // Nothing but the two names may be there.
    let more = take_snapshot(1, format!("{header}title = 1\n"))?;
    assert_eq!(read_snapshot(&more, layout)?.mistakes.len(), 1);
    Ok(())
}

#[test]
fn test_is_kept_compares_whole_states_to_the_last_bit() -> Outcome {
    let whole = project()?;
    let layout = &whole.sensor.calibration().layout;
    let state = changed()?;
    let mut snapshots = Snapshots::default();
    assert!(!is_kept(&state, snapshots.all(), layout));
    snapshots.add("a", TIME, State::default());
    snapshots.add("b", TIME, state.clone());
    let read = read_again(&with(snapshots.clone())?)?;

    let mut others = vec![state.clone(); 5];
    others[0].export.jpeg.quality = Default::default();
    others[1].last_guide = None;
    others[2].chain.edits[1].enabled ^= true;
    others[3].sensor_stage.white_balance = Default::default();
    others[4].chain.edits.pop();
    for snapshots in [&snapshots, &read] {
        assert!(is_kept(&state, snapshots.all(), layout));
        for other in &others {
            assert!(!is_kept(other, snapshots.all(), layout), "{other:?}");
        }
    }
    // Written in another way, it is still the same. One with mistakes is never the same.
    let text = text_of(&snapshots, 2)?;
    let reworded = text.replacen("[sensor_stage]", "# mine\n[ sensor_stage ]", 1);
    let reworded = take_snapshot(1, reworded)?;
    assert!(is_kept(&state, &[reworded], layout));
    let faulty = take_snapshot(1, format!("{text}magic = 1\n"))?;
    assert!(!is_kept(&state, &[faulty], layout));
    // What comes before the usual text counts too.
    let moved = State {
        last_guide: None,
        ..state.clone()
    };
    let usual = write_state(&moved, layout);
    let header = "name = ''\ntime = 2027-01-02T03:04:05+00:00\n";
    let guide = take_snapshot(
        1,
        format!("{header}last_guide = {{ guide = \"thirds\" }}\n{usual}"),
    )?;
    assert!(!is_kept(&moved, &[guide], layout));
    Ok(())
}

#[test]
fn test_is_kept_tells_zeros_of_both_signs_apart() -> Outcome {
    use editor_core::edit::{Edit, EditKind};
    use editor_core::exposure::Exposure;

    let whole = project()?;
    let layout = &whole.sensor.calibration().layout;
    let with_stops = |stops| -> Result<State, Box<dyn Error>> {
        let edits = vec![Edit::new(EditKind::Exposure(Exposure::new(1, stops)?))];
        Ok(State {
            chain: EditChain { edits },
            ..State::default()
        })
    };
    let mut snapshots = Snapshots::default();
    snapshots.add("", TIME, with_stops(0.0)?);
    for snapshots in [snapshots.clone(), read_again(&with(snapshots)?)?] {
        assert!(is_kept(&with_stops(0.0)?, snapshots.all(), layout));
        assert!(!is_kept(&with_stops(-0.0)?, snapshots.all(), layout));
    }
    Ok(())
}

#[test]
fn test_many_snapshots_are_saved_and_read_again() -> Outcome {
    let mut snapshots = Snapshots::default();
    for second in 0..Snapshots::MOST {
        let time = LocalTime {
            second: (second % 60) as u8,
            ..TIME
        };
        snapshots.add("a", time, State::starting(0.72));
    }
    let read = read_again(&with(snapshots.clone())?)?;
    assert_eq!(read.all().len(), usize::from(Snapshots::MOST));
    let last = read.get(Snapshots::MOST).ok_or("no last one")?;
    assert_eq!(last.time.second, ((Snapshots::MOST - 1) % 60) as u8);
    let whole = project()?;
    let layout = &whole.sensor.calibration().layout;
    assert!(is_kept(&State::starting(0.72), read.all(), layout));
    assert!(!is_kept(&State::starting(1.72), read.all(), layout));
    Ok(())
}
