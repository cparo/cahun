use std::error::Error;
use std::process::Command;
use std::sync::Arc;

use editor_core::compose::{ChosenRatio, Compose, Guide, Placed, Ratio, Spiral};
use editor_core::develop::WhiteBalanceSetting;
use editor_core::edit::{Edit, EditChain, EditKind, Need};
use editor_core::export::{ChromaSubsampling, ExportFormat, JpegQuality};
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::sensor::AspectRatio;
use editor_core::setting::NumberSetting;
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};
use editor_core::white_balance::ChosenLight;
use test_files::folder::{TemporaryFolder, link};
use toml::Spanned;
use toml::de::DeValue;

use super::*;
use crate::preset::read_preset;
use crate::saved_project::tests::{FaultyDisk, Stage};
use crate::state::tests::{changed, x_trans};

type Outcome = Result<(), Box<dyn Error>>;

/// The state that a preset saved from this one gives a photo.
fn without_left_out(state: &State) -> Result<State, Box<dyn Error>> {
    let mut state = state.clone();
    let edits = &mut state.chain.edits;
    edits.retain(|edit| edit.enabled);
    for edit in edits {
        if let EditKind::Compose(compose) = &mut edit.kind {
            *compose = compose.with_angle(0.0)?.with_placed(None);
        }
    }
    state.last_guide = None;
    Ok(state)
}

/// Saves this state as a preset, and gives what is read from it. Saving that again must give the same file.
fn save_and_read(state: &State) -> Result<State, Box<dyn Error>> {
    let folder = TemporaryFolder::new()?;
    let [first, second] = ["a.toml", "b.toml"].map(|name| folder.path().join(name));
    let layout = x_trans()?;
    write_preset(&first, state, &layout, Existing::Keep)?;
    let read: State = read_preset(&first)?.into();
    write_preset(&second, &read, &layout, Existing::Keep)?;
    assert_eq!(std::fs::read(&first)?, std::fs::read(&second)?);
    assert_eq!(std::fs::read_dir(folder.path())?.count(), 2);
    Ok(read)
}

/// All of a state, with every number exact. Unlike a comparison, this tells 0 from -0.
fn exact(state: &State) -> String {
    format!("{state:?}")
}

#[test]
fn test_write_preset_is_read_back_without_skipped_edits() -> Outcome {
    let changed = changed()?;
    let read = save_and_read(&changed)?;
    assert_eq!(read, without_left_out(&changed)?);
    assert_eq!((changed.chain.edits.len(), read.chain.edits.len()), (5, 3));
    let Some(EditKind::ToneCurve(curve)) = read.chain.edits.first().map(|edit| &edit.kind) else {
        return Err("no curve".into());
    };
    let split: Vec<bool> = curve.points().iter().map(|point| point.split).collect();
    assert_eq!(split, [false, true, false]);
    for room in [0.72, 1.72, 2.72] {
        let starting = State::starting(room);
        let read = save_and_read(&starting)?;
        assert_eq!(read.chain, starting.chain);
        let (stage, expected) = (read.sensor_stage, starting.sensor_stage);
        assert_eq!(stage.white_balance, WhiteBalanceSetting::AsShot);
        // The default for the photo is named, so that it stays the same later.
        assert!(stage.demosaicing.is_some() && expected.demosaicing.is_none());
    }
    Ok(())
}

#[test]
fn test_write_preset_keeps_each_ratio_and_guide_but_no_place() -> Outcome {
    let two = |width, height| ChosenRatio::new(width, height).map(Ratio::Of);
    let spiral = Guide::GoldenRatio(Some(Spiral::default()));
    let placed = Some(Placed::new([12.5, 7.0], [600.0, 400.0])?);
    let turned = |ratio, guide| -> Result<Edit, Box<dyn Error>> {
        let compose = Compose::new(1, ratio, guide)?.with_angle(-3.5)?;
        Ok(Edit::new(EditKind::Compose(compose.with_placed(placed))))
    };
    let skipped = Edit {
        enabled: false,
        ..turned(Ratio::Free, Guide::None)?
    };
    let exposure = Edit::new(EditKind::Exposure(Exposure::new(1, 0.5)?));
    let mut state = State::default();
    // A project can have several, which all stay in their places.
    state.chain.edits = vec![
        turned(Ratio::AsShot, Guide::Thirds)?,
        exposure,
        turned(two(2, 3).ok_or("no ratio")?, spiral)?,
        skipped,
        turned(Ratio::FullImage, Guide::Diagonals)?,
        turned(Ratio::Free, Guide::None)?,
    ];
    state.last_guide = Some(Guide::CenterLines);
    let read = save_and_read(&state)?;
    assert_eq!(read.chain, without_left_out(&state)?.chain);
    assert_eq!((read.chain.edits.len(), read.last_guide), (5, None));
    // One that is as shot needs nothing, whatever frame it had. The ratio of an upright photo lies in one that lies.
    let camera = AspectRatio {
        width: 3,
        height: 2,
    };
    for (size, expected) in [((6000, 4000), (3, 2)), ((4000, 6000), (2, 3))] {
        let suited = read.clone().suited_to(&Framing::new(size, camera));
        let found: Vec<_> = suited.chain.waiting().collect();
        let ratio = two(expected.0, expected.1).ok_or("no ratio")?;
        let needs = [(2, ratio), (3, Ratio::FullImage), (4, Ratio::Free)];
        assert_eq!(found, needs.map(|(at, ratio)| (at, Need::Frame(ratio))));
    }
    Ok(())
}

/// Values from the whole range of this setting: its ends and their neighbors, 0 in both its forms, tiny ones, the
/// default, and many in between.
fn values(setting: &NumberSetting) -> Vec<f32> {
    let NumberSetting { min, max, default } = *setting;
    let special = [
        min,
        min.next_up(),
        max,
        max.next_down(),
        default,
        0.0,
        -0.0,
        f32::from_bits(1),
        -f32::from_bits(1),
        f32::MIN_POSITIVE,
        0.1,
        1.0 / 3.0,
    ];
    let mut bits = 1_u32;
    let spread = (0..3000).map(|_| {
        bits = bits.wrapping_mul(0x915f_77f5).wrapping_add(0x6d2b_79f5);
        min + (max - min) * (bits as f32 / u32::MAX as f32)
    });
    let all = special.into_iter().chain(spread);
    all.filter(|value| setting.check(*value).is_ok()).collect()
}

#[test]
fn test_write_preset_keeps_every_number_bit_for_bit() -> Outcome {
    let [stops, amounts, sizes, thresholds, limits] = [
        &Exposure::STOPS,
        &Sharpening::AMOUNT,
        &Sharpening::DETAIL_SIZE,
        &Sharpening::NOISE_THRESHOLD,
        &Sharpening::DETAIL_LIMIT,
    ]
    .map(values);
    let [temperatures, tints, noise, chroma, grid] = [
        &ChosenLight::TEMPERATURE,
        &ChosenLight::TINT,
        &NoiseReduction::AMOUNT,
        &ToneCurve::CHROMA,
        &ToneCurve::GRID,
    ]
    .map(values);
    let at = |values: &[f32], place: usize| values[place % values.len()];
    let point = |input, output, left, right| CurvePoint {
        at: Position::new(input, output),
        left,
        right,
        split: true,
    };
    // Many edits in each of a few presets cover as much as many presets, in far less time.
    for start in (0..3012).step_by(251) {
        let mut state = State::default();
        let light = ChosenLight::new(at(&temperatures, start), at(&tints, start))?;
        state.sensor_stage.white_balance = WhiteBalanceSetting::Light(light);
        state.sensor_stage.noise_reduction = NoiseReduction::new(1, at(&noise, start))?;
        for place in start..start + 251 {
            let settings = SharpeningSettings {
                amount: at(&amounts, place),
                detail_size: at(&sizes, place),
                noise_threshold: at(&thresholds, place),
                detail_limit: at(&limits, place),
            };
            let [low, high] = [at(&grid, place), at(&grid, place + 1)];
            let points = vec![
                point(-12.0, low, None, Some(Position::new(-4.0, high))),
                point(4.0, high, Some(Position::new(-4.0, low)), None),
            ];
            let curve = ToneCurve::new(1, points, true, at(&chroma, place))?;
            let kinds = [
                EditKind::Exposure(Exposure::new(1, at(&stops, place))?),
                EditKind::Sharpening(Sharpening::new(1, settings)?),
                EditKind::ToneCurve(curve),
            ];
            state.chain.edits.extend(kinds.map(Edit::new));
        }
        let mut expected = state.clone();
        let read = save_and_read(&state)?;
        expected.sensor_stage.demosaicing = read.sensor_stage.demosaicing;
        assert!(exact(&read) == exact(&expected), "from {start}");
    }
    // The sensor stage has one of each number, so these need a preset each.
    for (place, temperature) in temperatures.iter().enumerate() {
        let mut state = State::default();
        let light = ChosenLight::new(*temperature, at(&tints, place))?;
        state.sensor_stage.white_balance = WhiteBalanceSetting::Light(light);
        state.sensor_stage.noise_reduction = NoiseReduction::new(1, at(&noise, place))?;
        let text = write_preset_text(&state, &x_trans()?);
        let read = crate::preset::parse_state(text.as_bytes(), crate::preset::Layout::Preset)?;
        state.sensor_stage.demosaicing = read.sensor_stage.demosaicing;
        assert_eq!(exact(&read), exact(&state));
    }
    Ok(())
}

#[test]
fn test_write_preset_keeps_every_export_setting() -> Outcome {
    for format in [ExportFormat::Jpeg, ExportFormat::Tiff] {
        for chroma_subsampling in ChromaSubsampling::ALL {
            for quality in [1, 95, 100] {
                let mut state = State::default();
                state.export.format = format;
                state.export.jpeg.chroma_subsampling = chroma_subsampling;
                state.export.jpeg.quality = JpegQuality::new(quality).ok_or("no quality")?;
                assert_eq!(save_and_read(&state)?.export, state.export);
            }
        }
    }
    Ok(())
}

#[test]
fn test_write_preset_never_writes_one_that_cannot_be_read() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("a.toml");
    let save = |edits: Vec<Edit>| {
        let chain = EditChain { edits };
        let state = State {
            chain,
            ..State::default()
        };
        write_preset(&path, &state, &x_trans()?, Existing::ReplaceIf(&|| true))?;
        Ok::<_, Box<dyn Error>>(())
    };
    let exposure = Edit::new(EditKind::Exposure(Exposure::new(1, 0.5)?));
    save(vec![exposure.clone(); MAX_EDITS])?;
    assert_eq!(read_preset(&path)?.chain.edits.len(), MAX_EDITS);
    let before = std::fs::read(&path)?;
    let error = save(vec![exposure; MAX_EDITS + 1]).err();
    assert!(error.is_some_and(|error| error.to_string().contains("1,000 edits")));
    // As many curves with as many points as there can be, each number as long as it gets.
    let number = |place: usize| -11.0 + place as f32 * 0.987_654_3;
    let points = (0..ToneCurve::MAX_POINTS).map(|place| {
        let input = match place {
            0 => -12.0,
            15 => 4.0,
            _ => number(place),
        };
        let at = Position::new(input, -1.234_567_8);
        CurvePoint {
            at,
            left: (place > 0).then_some(at),
            right: (place < 15).then_some(at),
            split: true,
        }
    });
    let curve = ToneCurve::new(1, points.collect(), true, 1.0)?;
    let curve = Edit::new(EditKind::ToneCurve(curve));
    let error = save(vec![curve; MAX_EDITS]).err();
    assert!(error.is_some_and(|error| error.to_string().contains("1 MiB")));
    assert!(std::fs::read(&path)? == before);
    assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
    Ok(())
}

#[test]
fn test_write_preset_replaces_only_the_right_file() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("a.toml");
    let (state, layout) = (changed()?, x_trans()?);
    let save = |existing| write_preset(&path, &state, &layout, existing);
    // Without a file there, nothing has to be asked.
    save(Existing::ReplaceIf(&|| false))?;
    let new = std::fs::read(&path)?;
    std::fs::write(&path, "theirs")?;
    let kept = save(Existing::Keep);
    assert!(matches!(kept, Err(PresetSaveError::AlreadyExists)));
    let changed = save(Existing::ReplaceIf(&|| false));
    assert!(matches!(changed, Err(PresetSaveError::Changed)));
    assert_eq!(std::fs::read(&path)?, b"theirs");
    save(Existing::ReplaceIf(&|| true))?;
    assert!(std::fs::read(&path)? == new);
    assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
    Ok(())
}

#[test]
fn test_failed_save_leaves_the_old_preset_and_no_other_file() -> Outcome {
    let (state, layout) = (changed()?, x_trans()?);
    for stage in [Stage::Create, Stage::Write, Stage::Flush, Stage::Rename] {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("a.toml");
        let disk = FaultyDisk::failing_at(stage);
        let save = |existing| write_on(&*disk, &path, &state, &layout, existing);
        for existing in [Existing::Keep, Existing::ReplaceIf(&|| true)] {
            let result = save(existing);
            assert!(
                matches!(result, Err(PresetSaveError::Write(_))),
                "{stage:?}"
            );
            assert_eq!(std::fs::read_dir(folder.path())?.count(), 0, "{stage:?}");
        }
        std::fs::write(&path, "old # mine")?;
        assert!(save(Existing::ReplaceIf(&|| true)).is_err());
        assert_eq!(std::fs::read(&path)?, b"old # mine", "{stage:?}");
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 1, "{stage:?}");
    }
    // In a folder that is not there.
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("missing").join("a.toml");
    let result = write_preset(&path, &state, &layout, Existing::Keep);
    assert!(matches!(result, Err(PresetSaveError::Write(_))));
    Ok(())
}

#[test]
fn test_write_preset_keeps_a_file_that_appears_meanwhile() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("a.toml");
    let theirs = path.clone();
    let disk: Arc<FaultyDisk> = FaultyDisk::with(Stage::Flush, move || {
        let _ = std::fs::write(&theirs, "theirs");
    });
    let result = write_on(&*disk, &path, &changed()?, &x_trans()?, Existing::Keep);
    assert!(matches!(result, Err(PresetSaveError::AlreadyExists)));
    assert_eq!(std::fs::read(&path)?, b"theirs");
    assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
    Ok(())
}

/// Files with the quotes that TOML has, and whether each has a comment.
const QUOTED: &[(&str, Comments)] = &[
    ("", Comments::None),
    ("# mine", Comments::Some),
    ("a = 1 # mine", Comments::Some),
    ("a = 1\n\t#", Comments::Some),
    ("a = [ # mine\n1,\n]", Comments::Some),
    ("[a] # mine", Comments::Some),
    ("a = 'b'# mine", Comments::Some),
    ("a = 2026-01-01 # mine", Comments::Some),
    // In each of the four kinds of quotes, and in names.
    ("a = \"# no\"", Comments::None),
    ("a = '# no'", Comments::None),
    ("a = \"\"\"# no\n# no\"\"\"", Comments::None),
    ("a = '''# no\n# no'''", Comments::None),
    ("\"# no\" = 1", Comments::None),
    ("['# no'.\"#\"]", Comments::None),
    ("a = { '#' = [\"#\", '#'] }", Comments::None),
    // What looks like the end of a quoted text, or like its start.
    ("a = \"\\\"# no\"", Comments::None),
    ("a = \"\\\\\" # mine", Comments::Some),
    ("a = '\\' # mine", Comments::Some),
    ("a = '\\'\nb = '# no'", Comments::None),
    ("a = \"'\" # '", Comments::Some),
    ("a = '\"'\nb = '#\"'", Comments::None),
    ("a = \"\"\nb = \"# no\"", Comments::None),
    ("a = '' # mine", Comments::Some),
    ("a = \"\"\"\"\"\" # mine", Comments::Some),
    ("a = '''''' # mine", Comments::Some),
    ("a = \"\"\"\" # no\"\"\"", Comments::None),
    ("a = \"\"\" # no\"\"\"\"", Comments::None),
    ("a = \"\"\" # no\"\"\"\"\" # mine", Comments::Some),
    ("a = ''''' # no'''''\nb = '# no'", Comments::None),
    ("a = \"\"\"\\\"\"\" # no\"\"\"", Comments::None),
    ("a = \"\"\"\\\\\"\"\" # mine", Comments::Some),
    ("a = '''\\''' # mine", Comments::Some),
    ("a = \"ä # no\" # ä", Comments::Some),
    ("a = \"ä\\\\# no\"", Comments::None),
];

#[test]
fn test_comments_in_looks_only_outside_quotes() {
    for (text, expected) in QUOTED {
        assert_eq!(comments_in(text.as_bytes()), *expected, "{text}");
    }
}

/// Where the names and texts in this value are, each with its quotes.
fn find_quoted(value: &Spanned<DeValue<'_>>, found: &mut Vec<std::ops::Range<usize>>) {
    match value.get_ref() {
        DeValue::String(_) => found.push(value.span()),
        DeValue::Array(list) => list.iter().for_each(|value| find_quoted(value, found)),
        DeValue::Table(table) => {
            for (name, value) in table.iter() {
                found.push(name.span());
                find_quoted(value, found);
            }
        }
        _ => {}
    }
}

#[test]
fn test_has_comment_agrees_with_the_places_that_the_parser_gives() {
    // Every text of up to 7 of these, as the value of a setting and then more.
    let parts = ["\"", "'", "#", "\\", "\n", "b=", "\"\"\""];
    let (mut valid, mut with_comment) = (0, 0);
    for length in 0..=7 {
        for mut number in 0..parts.len().pow(length) {
            let mut text = "a=".to_owned();
            for _ in 0..length {
                text.push_str(parts[number % parts.len()]);
                number /= parts.len();
            }
            let (file, errors) = DeTable::parse_recoverable(&text);
            if !errors.is_empty() {
                continue;
            }
            let mut quoted = Vec::new();
            for (name, value) in file.get_ref().iter() {
                quoted.push(name.span());
                find_quoted(value, &mut quoted);
            }
            let mut signs = text.match_indices('#');
            let expected = signs.any(|(at, _)| !quoted.iter().any(|span| span.contains(&at)));
            assert_eq!(has_comment(&text), expected, "{text}");
            valid += 1;
            with_comment += usize::from(expected);
        }
    }
    assert!(valid > 1000 && with_comment > 100, "{valid} {with_comment}");
}

#[test]
fn test_has_comment_survives_any_text() {
    // Only valid TOML is asked about, but nothing else may go wrong either.
    for (text, _) in QUOTED {
        for (at, _) in text.char_indices() {
            has_comment(&text[at..]);
            has_comment(&text[..at]);
        }
    }
}

#[test]
fn test_comments_in_cannot_tell_for_what_is_no_preset() {
    let mut large = vec![b'x'; MAX_FILE_BYTES as usize];
    for (contents, expected) in [
        (&b"a = # mine"[..], Comments::Unknown),
        (b"a = \"# no", Comments::Unknown),
        (b"Notes\n# First", Comments::Unknown),
        (b"\xff # mine", Comments::Unknown),
        (b"\xff\0", Comments::None),
        (b"a = ", Comments::None),
        (&large, Comments::None),
    ] {
        assert_eq!(comments_in(contents), expected);
    }
    large.push(b'x');
    assert_eq!(comments_in(&large), Comments::Unknown);
    // Nothing that is nested or repeated as often as it fits is too much.
    let half = MAX_FILE_BYTES as usize / 2 - 10;
    for (contents, expected) in [
        (format!("a={}#", "[".repeat(half)), Comments::Unknown),
        (format!("a='{}'", "#".repeat(half)), Comments::None),
        (format!("a=[{}]#", "'',".repeat(half / 2)), Comments::Some),
    ] {
        assert_eq!(comments_in(contents.as_bytes()), expected);
    }
}

#[test]
fn test_find_comments_reads_only_files_and_changes_none() -> Outcome {
    let folder = TemporaryFolder::new()?;
    let at = |name: &str| folder.path().join(name);
    std::fs::write(at("mine.toml"), "a = 1 # mine")?;
    std::fs::write(at("plain.toml"), "a = '#'")?;
    let is_link = link(&at("mine.toml"), &at("link.toml"));
    let _ = Command::new("mkfifo").arg(at("pipe.toml")).status();
    assert_eq!(find_comments(&at("mine.toml")), Comments::Some);
    assert_eq!(find_comments(&at("plain.toml")), Comments::None);
    assert_eq!(find_comments(&at("missing.toml")), Comments::None);
    assert_eq!(find_comments(folder.path()), Comments::Unknown);
    if is_link {
        // The file that it leads to stays.
        assert_eq!(find_comments(&at("link.toml")), Comments::None);
    }
    if at("pipe.toml").exists() {
        assert_eq!(find_comments(&at("pipe.toml")), Comments::Unknown);
    }
    assert_eq!(std::fs::read(at("mine.toml"))?, b"a = 1 # mine");
    Ok(())
}
