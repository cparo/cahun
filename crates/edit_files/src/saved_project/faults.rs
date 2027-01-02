//! Tests of projects whose current state has edits, settings or versions that a Cahun cannot use.

use std::error::Error;

use editor_core::develop::{SensorStage, WhiteBalanceSetting};
use editor_core::edit::EditKind;
use editor_core::snapshot::{Kept, LocalTime, Snapshot};
use test_files::folder::TemporaryFolder;

use super::tests::{FaultyDisk, Outcome, Stage, names};
use super::*;
use crate::known::Removal;
use crate::preset::{EDITS, MAX_FILE_BYTES};
use crate::project::read_project;
use crate::project::tests::project;
use crate::snapshot::{content, is_kept, read_snapshot, take_snapshot};
use crate::state::tests::changed;
use crate::state::write_state;

/// A made-up Cahun from before there was sharpening.
const OLDER: Known = Known {
    edits: &[EDITS[0], EDITS[1], EDITS[3]],
    removed: &[],
};

/// A made-up Cahun that once had versions 0 and 7 of some things, and has version 1 now.
const LATER: Known = Known {
    edits: EDITS,
    removed: &[
        removal("exposure", 0),
        removal("exposure", 7),
        removal("fix_hot_pixels", 0),
        removal("markesteijn", 0),
    ],
};

const fn removal(of: &'static str, version: u32) -> Removal {
    Removal {
        of,
        version,
        release: "9.0",
    }
}

const TIME: LocalTime = LocalTime {
    year: 2027,
    month: 1,
    day: 2,
    hour: 3,
    minute: 4,
    second: 5,
    offset: -210,
};

/// An edit that no Cahun knows.
const UNKNOWN: &str = "[[edit]]\ntype = \"magic\" # mine\npower = 3\n";

/// A folder with the made-up project in it, whose file has this text for its state, and the place of that.
fn with_text(text: &str) -> Result<(TemporaryFolder, PathBuf), Box<dyn Error>> {
    with_project(&project()?, text)
}

fn with_project(
    project: &Project,
    text: &str,
) -> Result<(TemporaryFolder, PathBuf), Box<dyn Error>> {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("a.cahun");
    let mut file = Vec::new();
    write_with_text(project, text, &mut file)?;
    std::fs::write(&path, file)?;
    Ok((folder, path))
}

/// Opens a project that has faults.
fn open(
    disk: Arc<dyn Disk>,
    path: &Path,
    known: &Known,
) -> Result<(SavedProject, Faults), Box<dyn Error>> {
    let (project, faults) = SavedProject::open_on(disk, path, known)?;
    Ok((project, faults.ok_or("no faults")?))
}

/// The project's snapshots, and one that keeps the state as it was read.
fn keeping(project: &SavedProject, faults: &Faults) -> Snapshots {
    let mut snapshots = project.project().snapshots.clone();
    let kept = Kept::Loaded(Arc::clone(&faults.text));
    snapshots.add_kept(Snapshot::IGNORED, TIME, kept);
    snapshots
}

/// What the file at `path` has for its last snapshot, without the lines with its name and time.
fn kept_text(path: &Path) -> Result<String, Box<dyn Error>> {
    let project = read_project(path)?;
    let snapshot = project.snapshots.all().last().ok_or("no snapshot")?;
    assert_eq!((&*snapshot.name, snapshot.time), (Snapshot::IGNORED, TIME));
    let text = content(snapshot, &project.sensor.calibration().layout);
    let (mark, text) = match text.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", &*text),
    };
    let header = format!(
        "name = \"{}\"\ntime = 2027-01-02T03:04:05-03:30\n\n",
        Snapshot::IGNORED
    );
    let rest = text.strip_prefix(&header).ok_or("another beginning")?;
    Ok(format!("{mark}{rest}"))
}

#[test]
fn test_skipped_edit_is_kept_and_comes_back_in_a_cahun_that_knows_it() -> Outcome {
    let whole = project()?;
    let layout = &whole.sensor.calibration().layout;
    let state = changed()?;
    let is_sharpening = |kind: &EditKind| matches!(kind, EditKind::Sharpening(_));
    assert!(
        state
            .chain
            .edits
            .iter()
            .any(|edit| is_sharpening(&edit.kind))
    );
    let text = format!("# by hand\n{}# the end", write_state(&state, layout));
    let (folder, path) = with_text(&text)?;
    let before = std::fs::read(&path)?;

    let (mut saved, faults) = open(Arc::new(SystemDisk), &path, &OLDER)?;
    assert_eq!(faults.mistakes.len(), 1);
    assert!(faults.mistakes[0].problem.contains("\"sharpening\""));
    assert_eq!((&*faults.text, &faults.updated), (text.as_str(), &None));
    let mut expected = state.clone();
    expected
        .chain
        .edits
        .retain(|edit| !is_sharpening(&edit.kind));
    assert_eq!(saved.project().state, expected);
    // Opening wrote nothing.
    assert!(std::fs::read(&path)? == before);
    assert_eq!(names(&folder)?, ["a.cahun"]);

    saved.save(&expected, &keeping(&saved, &faults), false)?;
    assert_eq!(kept_text(&path)?, text);
    // That Cahun now opens it without a question, and its other snapshots are as they were.
    let (again, faults) = SavedProject::open_on(Arc::new(SystemDisk), &path, &OLDER)?;
    assert_eq!((&again.project().state, faults), (&expected, None));
    let snapshots = again.project().snapshots.all();
    assert_eq!(snapshots[..2], whole.snapshots.all()[..]);

    // One that knows the edit gets all of it back.
    let kept = read_snapshot(&snapshots[2], layout)?;
    assert_eq!(kept, state.into());
    Ok(())
}

#[test]
fn test_kept_text_is_the_same_byte_for_byte() -> Outcome {
    for text in [
        UNKNOWN.to_owned(),
        format!("\u{feff}{UNKNOWN}"),
        format!("\u{feff}\r\n{}", UNKNOWN.replace('\n', "\r\n")),
        UNKNOWN.trim_end().to_owned(),
        format!("\n\n  \t# caf\u{e9} \u{202e}\n{UNKNOWN}\n\n \t"),
        "magic = '''\n[sensor_stage]\nname = 3\n'''".to_owned(),
        // These names mean nothing in a table.
        format!("{UNKNOWN}name = \"a\"\ntime = 1\n"),
        "sensor_stage.magic = 1\n\"last_guide\" = 3\r\n# the end".to_owned(),
    ] {
        let (_folder, path) = with_text(&text)?;
        let (mut saved, faults) = open(Arc::new(SystemDisk), &path, &KNOWN)?;
        let (state, snapshots) = (saved.project().state.clone(), keeping(&saved, &faults));
        saved.save(&state, &snapshots, false)?;
        assert_eq!(kept_text(&path)?, text);
        // Another name leaves the rest alone.
        let mut renamed = read_project(&path)?.snapshots;
        let number = renamed.all().last().ok_or("none")?.number();
        renamed.rename(number, "b");
        saved.save(&state, &renamed, false)?;
        renamed.rename(number, Snapshot::IGNORED);
        saved.save(&state, &renamed, false)?;
        assert_eq!(kept_text(&path)?, text);
        // In the window that took it, it reads like in one that finds it in the file.
        let layout = &saved.project().sensor.calibration().layout;
        let [taken, read] = [&snapshots, &renamed].map(|all| all.get(number));
        let [taken, read] = [taken.ok_or("none")?, read.ok_or("none")?];
        let checked = read_snapshot(taken, layout)?;
        assert_eq!(checked, read_snapshot(read, layout)?);
        assert!(!checked.mistakes.is_empty());
        for kept in [taken, read] {
            assert!(!is_kept(&state, std::slice::from_ref(kept), layout));
        }
    }
    Ok(())
}

#[test]
fn test_faulty_settings_get_their_default_and_faulty_edits_go() -> Outcome {
    let text = "[sensor_stage]\n\
        white_balance = { temperature = 5000, tint = 999 }\n\
        fix_hot_pixels = { version = 2, enabled = false }\n\
        noise_reduction = { amount = 0.5 }\n\
        demosaicing = { method = \"ahd\" }\n\
        [export]\nformat = \"png\"\n\
        [jpeg_export]\nquality = 80\nchroma_subsampling = \"9:9:9\"\n\
        [last_guide]\nguide = \"thirds\"\nspiral = {}\n\
        [[edit]]\ntype = \"compose\"\nangle = 3\ncenter = [1, 2]\n\
        [[edit]]\ntype = \"compose\"\nangle = 4\n\
        [[edit]]\ntype = \"compose\"\nenabled = 1\n\
        [[edit]]\ntype = \"compose\"\nratio = \"1:1\"\nenabled = false\n";
    let (_folder, path) = with_text(text)?;
    let (saved, faults) = open(Arc::new(SystemDisk), &path, &KNOWN)?;
    assert_eq!(faults.mistakes.len(), 8, "{:?}", faults.mistakes);
    let state = &saved.project().state;
    let stage = &state.sensor_stage;
    let default = SensorStage::default();
    assert_eq!(stage.white_balance, WhiteBalanceSetting::AsShot);
    assert_eq!(stage.hot_pixel_fix, default.hot_pixel_fix);
    assert_eq!(stage.demosaicing, None);
    assert_eq!(stage.noise_reduction.amount(), 0.5);
    assert_eq!((state.export.format, state.last_guide), Default::default());
    assert_eq!(state.export.jpeg.quality.get(), 80);
    // Nothing takes the place of the compose edits that are left out.
    let angles = state.chain.edits.iter().map(|edit| match &edit.kind {
        EditKind::Compose(compose) => Some(compose.angle()),
        _ => None,
    });
    assert_eq!(angles.collect::<Vec<_>>(), [Some(4.0), Some(0.0)]);
    Ok(())
}

#[test]
fn test_current_versions_are_offered_only_where_there_is_one() -> Outcome {
    let old = "[sensor_stage]\nfix_hot_pixels = { version = 0, enabled = false }\n\
        demosaicing = { method = \"markesteijn\", version = 0 }\n\
        [[edit]]\ntype = \"exposure\"\nversion = 0\nstops = 2\n\
        [[edit]]\ntype = \"exposure\"\nversion = 7.0\n";
    for (more, count) in [("", 4), (UNKNOWN, 5)] {
        let (_folder, path) = with_text(&format!("{old}{more}"))?;
        let (saved, faults) = open(Arc::new(SystemDisk), &path, &LATER)?;
        let found: Vec<String> = faults.mistakes.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), count, "{found:?}");
        assert_eq!(
            found[2],
            "line 6: edit 1 (exposure): \"version\" is 0, which is no longer supported since Cahun 9.0; the current \
             version is 1"
        );
        // Without them, all is skipped.
        assert!(saved.project().state.chain.edits.is_empty());
        let updated = faults.updated.ok_or("not offered")?;
        assert_eq!(updated.is_whole, more.is_empty());
        let stops = updated
            .state
            .chain
            .edits
            .iter()
            .map(|edit| match &edit.kind {
                EditKind::Exposure(exposure) => Some((exposure.version(), exposure.stops())),
                _ => None,
            });
        assert_eq!(stops.collect::<Vec<_>>(), [Some((1, 2.0)), Some((1, 0.0))]);
        assert!(!updated.state.sensor_stage.hot_pixel_fix.enabled());
        assert!(updated.state.sensor_stage.demosaicing.is_some());
        // This Cahun has removed none, and takes them for unknown.
        let (_, faults) = open(Arc::new(SystemDisk), &path, &KNOWN)?;
        assert_eq!(faults.updated, None);
        assert!(
            faults.mistakes[2]
                .problem
                .contains("perhaps from a newer Cahun")
        );
    }
    for none in [
        UNKNOWN,
        // No release had this version, and the settings do not suit the current one.
        "[[edit]]\ntype = \"exposure\"\nversion = 5\n",
        "[[edit]]\ntype = \"exposure\"\nversion = 0\nlight = 3\n",
        "[[edit]]\ntype = \"sharpening\"\nversion = 0\n",
    ] {
        let (_folder, path) = with_text(none)?;
        let (_, faults) = open(Arc::new(SystemDisk), &path, &LATER)?;
        assert_eq!(faults.updated, None, "{none}");
    }
    Ok(())
}

#[test]
fn test_open_refuses_faults_that_no_snapshot_can_keep() -> Outcome {
    let mut full = project()?;
    for _ in full.snapshots.all().len()..usize::from(Snapshots::MOST) {
        full.snapshots.add("", TIME, State::default());
    }
    assert!(full.snapshots.is_full());
    // Nearly as much as all snapshots together may hold.
    let mut heavy = project()?;
    let commas = format!(
        "name = ''\ntime = 2027-01-02T03:04:05Z\na = [{}]",
        "1,".repeat(990_000)
    );
    let heavy_ones = (1..=10).map(|number| take_snapshot(number, commas.clone()));
    let heavy_ones = heavy_ones.collect::<Result<Vec<_>, _>>()?;
    heavy.snapshots = Snapshots::new(heavy_ones).ok_or("out of order")?;
    let much = format!("{UNKNOWN}a = [{}]\n", "1,".repeat(200_000));
    let plain = project()?;
    for (project, text, why) in [
        (&full, UNKNOWN, "9999 snapshots already"),
        (&heavy, much.as_str(), "together hold more"),
        (&plain, "name = \"a\"\n", "outside its tables"),
        (&plain, "time.a = 1\n", "outside its tables"),
        (&plain, "[[name]]\n", "outside its tables"),
    ] {
        let (_folder, path) = with_project(project, text)?;
        let before = std::fs::read(&path)?;
        let problem = SavedProject::open(&path).err().ok_or("accepted")?;
        assert!(
            matches!(problem, ProjectError::CannotKeep { .. }),
            "{problem}"
        );
        let problem = problem.to_string();
        assert!(
            problem.contains(why) && problem.contains("\nline "),
            "{problem}"
        );
        assert!(std::fs::read(&path)? == before);
    }
    // Without faults, it opens all the same.
    for project in [&full, &heavy] {
        let (_folder, path) = with_project(project, "")?;
        assert!(SavedProject::open(&path)?.1.is_none());
    }
    Ok(())
}

#[test]
fn test_largest_state_can_still_be_kept() -> Outcome {
    let most = MAX_FILE_BYTES as usize;
    for filling in ["\n", "夜"] {
        let mut text = format!("{UNKNOWN}# ");
        text.push_str(&filling.repeat((most - text.len()) / filling.len()));
        text.push_str(&" ".repeat(most - text.len()));
        assert_eq!(text.len(), most);
        let (_folder, path) = with_text(&text)?;
        let (mut saved, faults) = open(Arc::new(SystemDisk), &path, &KNOWN)?;
        let state = saved.project().state.clone();
        saved.save(&state, &keeping(&saved, &faults), false)?;
        assert!(kept_text(&path)? == text);
    }
    Ok(())
}

#[test]
fn test_save_that_fails_leaves_the_faulty_project_and_can_be_tried_again() -> Outcome {
    for stage in [
        Stage::Copy,
        Stage::Open,
        Stage::Write,
        Stage::Flush,
        Stage::Rename,
    ] {
        let (folder, path) = with_text(UNKNOWN)?;
        let before = std::fs::read(&path)?;
        let (mut saved, faults) = open(FaultyDisk::failing_at(stage), &path, &KNOWN)?;
        let (state, snapshots) = (saved.project().state.clone(), keeping(&saved, &faults));
        let result = saved.save(&state, &snapshots, false);
        assert!(matches!(result, Err(SaveError::Failed(_))), "{stage:?}");
        assert!(std::fs::read(&path)? == before, "{stage:?}");
        assert_eq!(names(&folder)?, ["a.cahun"], "{stage:?}");
        // The snapshot is not lost with it.
        saved.disk = Arc::new(SystemDisk);
        saved.save(&state, &snapshots, false)?;
        assert_eq!(kept_text(&path)?, UNKNOWN);
    }
    Ok(())
}

#[test]
fn test_faulty_project_that_was_only_touched_has_not_changed() -> Outcome {
    let (_folder, path) = with_text(UNKNOWN)?;
    let (mut saved, faults) = open(Arc::new(SystemDisk), &path, &KNOWN)?;
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(100);
    File::options()
        .write(true)
        .open(&path)?
        .set_modified(later)?;
    let (state, snapshots) = (saved.project().state.clone(), keeping(&saved, &faults));
    saved.save(&state, &snapshots, false)?;
    assert_eq!(kept_text(&path)?, UNKNOWN);

    let (mut saved, faults) = open_again(&path, UNKNOWN)?;
    std::fs::write(&path, "theirs")?;
    let snapshots = keeping(&saved, &faults);
    let result = saved.save(&state, &snapshots, false);
    assert!(matches!(result, Err(SaveError::Changed)));
    assert_eq!(std::fs::read(&path)?, b"theirs");
    Ok(())
}

/// Puts a project with this text for its state at `path`, and opens that.
fn open_again(path: &Path, text: &str) -> Result<(SavedProject, Faults), Box<dyn Error>> {
    let (_folder, other) = with_text(text)?;
    std::fs::copy(other, path)?;
    open(Arc::new(SystemDisk), path, &KNOWN)
}

#[test]
fn test_open_never_panics_on_changed_states() -> Outcome {
    let curve = write_state(
        &State::starting(0.72),
        &project()?.sensor.calibration().layout,
    );
    let text = format!("{curve}{UNKNOWN}[last_guide]\nguide = \"none\"\n");
    let mut opened = 0;
    for at in 0..text.len() {
        for change in ["", "=", "\"", "[", "9", "\u{feff}"] {
            let changed = format!("{}{change}{}", &text[..at], &text[at + 1..]);
            let checked = crate::preset::check_state(
                changed.as_bytes(),
                crate::preset::Layout::Project,
                &LATER,
            );
            let Ok(checked) = checked else { continue };
            opened += 1;
            assert!(!checked.mistakes.is_empty());
            assert!(crate::snapshot::can_keep(&changed), "{changed}");
        }
    }
    assert!(opened > 0);
    Ok(())
}
