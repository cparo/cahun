use std::error::Error;

use editor_core::develop::{SensorStage, develop};
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::metadata::{Field, Place, Value};
use editor_core::workers::Workers;
use rawzip::{CompressionMethod, ZipArchiveWriter};
use test_files::folder::TemporaryFolder;

use super::*;
use crate::{description, state};

const SNAPSHOT: &str = "# kept\nname = \"caf\u{e9}\"\ntime = 2027-01-02T03:04:05+13:45\n\n\
    [sensor_stage]\nmagic = 3 # from a newer Cahun\n\n[[edit]]\ntype = \"bloom\"\n";

pub fn project() -> Result<Project, Box<dyn Error>> {
    let snapshots = vec![
        take_snapshot(1, SNAPSHOT.to_owned())?,
        take_snapshot(7, "name=''\ntime=2026-01-01 00:00:00Z".to_owned())?,
    ];
    Ok(Project {
        sensor: description::tests::sensor(&description::tests::example()?)?.into(),
        metadata: metadata::tests::example(),
        snapshots: Snapshots::new(snapshots).ok_or("out of order")?,
        state: state::tests::changed()?,
    })
}

pub fn write(project: &Project) -> Result<Vec<u8>, ProjectError> {
    let mut file = Vec::new();
    write_project(project, &mut file)?;
    Ok(file)
}

fn read_bytes(file: &[u8]) -> Result<Project, ProjectError> {
    let checked = read(file, file.len() as u64, &KNOWN)?;
    if checked.mistakes.is_empty() {
        return Ok(checked.project);
    }
    Err(ProjectError::Mistakes(checked.mistakes))
}

/// The names and contents of the entries of a project, to change and put back together.
type Parts = Vec<(String, Vec<u8>)>;

fn parts(project: &Project) -> Result<Parts, Box<dyn Error>> {
    let file = write(project)?;
    let archive = Archive::open(file.as_slice(), file.len() as u64)?;
    let entries = archive.entries()?;
    let values = project.sensor.values();
    let mut names = vec![EntryName::Description, EntryName::Metadata];
    names.extend(entries.snapshots().into_iter().map(EntryName::Snapshot));
    names.push(EntryName::State);
    let mut parts = Vec::new();
    for name in names {
        parts.push((name.path(), entries.text(name, u64::MAX)?.into_bytes()));
    }
    let values = values.iter().flat_map(|value| value.to_le_bytes());
    parts.insert(1, (EntryName::SensorValues.path(), values.collect()));
    Ok(parts)
}

/// An archive of these entries, each with this method, whatever a project may hold.
fn zip_with(parts: &Parts, method: CompressionMethod) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut archive = ZipArchiveWriter::new(Vec::new());
    for (name, content) in parts {
        let file = archive.new_file(name.as_str()).compression_method(method);
        let (mut entry, config) = file.start()?;
        let mut writer = config.wrap(&mut entry);
        writer.write_all(content)?;
        let (_, descriptor) = writer.finish()?;
        entry.finish(descriptor)?;
    }
    Ok(archive.finish()?)
}

fn zip(parts: &Parts) -> Result<Vec<u8>, Box<dyn Error>> {
    zip_with(parts, CompressionMethod::STORE)
}

/// The error that reading this file gives.
fn refusal(file: &[u8]) -> Result<ProjectError, Box<dyn Error>> {
    Ok(read_bytes(file).err().ok_or("accepted")?)
}

/// Checks that this file is refused as damaged, for a reason with this text in it.
fn assert_damaged(file: &[u8], expected: &str) -> Result<(), Box<dyn Error>> {
    match refusal(file)? {
        ProjectError::Damaged(problem) if problem.contains(expected) => Ok(()),
        other => Err(format!("{expected:?} was expected, not: {other}").into()),
    }
}

/// Where the place of each entry's local header is stored, in the list of entries.
fn list_records(file: &[u8]) -> Vec<usize> {
    let starts = file
        .windows(4)
        .enumerate()
        .filter(|(_, four)| four == b"PK\x01\x02");
    starts.map(|(at, _)| at).collect()
}

/// Checks that two projects are the same, number by number, bit by bit.
fn assert_same(one: &Project, other: &Project) {
    let exact = metadata::tests::exact;
    assert_eq!(exact(&one.metadata), exact(&other.metadata));
    assert_eq!(one.sensor, other.sensor);
    assert_eq!(one.snapshots, other.snapshots);
    assert_eq!(one.state, other.state);
}

#[test]
fn test_write_project_reads_back_the_same() -> Result<(), Box<dyn Error>> {
    let original = project()?;
    let file = write(&original)?;
    let found = read_bytes(&file)?;
    assert_same(&found, &original);
    // Written again, it is the same file, with its snapshots word for word.
    assert!(write(&found)? == file);
    assert!(
        file.windows(SNAPSHOT.len())
            .any(|w| w == SNAPSHOT.as_bytes())
    );
    Ok(())
}

#[test]
fn test_write_project_stores_plain_entries_in_order() -> Result<(), Box<dyn Error>> {
    let project = project()?;
    let parts = parts(&project)?;
    let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "project.toml",
            "sensor_values",
            "metadata.toml",
            "snapshots/0001.toml",
            "snapshots/0007.toml",
            "edits.toml"
        ]
    );
    // Nothing else is in the file, and each entry can be seen in it as it is.
    let file = write(&project)?;
    assert!(zip(&parts)? == file);
    assert_eq!(list_records(&file).len(), parts.len());
    for (name, content) in &parts {
        let found = file.windows(content.len()).any(|window| window == content);
        assert!(found, "{name}");
    }
    Ok(())
}

#[test]
fn test_read_refuses_wrong_entries() -> Result<(), Box<dyn Error>> {
    let parts = parts(&project()?)?;
    read_bytes(&zip(&parts)?)?;
    for at in 0..parts.len() {
        let name = &parts[at].0;
        let mut fewer = parts.clone();
        fewer.remove(at);
        if !name.starts_with("snapshots/") {
            let problem = if at == 0 { "project.toml" } else { name };
            assert_damaged(&zip(&fewer)?, &format!("{problem:?} is missing"))?;
        }
        let mut twice = parts.clone();
        twice.insert(at, parts[at].clone());
        assert_damaged(&zip(&twice)?, &format!("{name:?} is repeated"))?;
        twice.remove(at);
        twice.push(parts[at].clone());
        if at == 0 {
            assert_damaged(&zip(&twice)?, "\"project.toml\" is repeated")?;
        }
        if at > 0 && at + 1 < parts.len() {
            let mut moved = parts.clone();
            let part = moved.remove(at);
            moved.push(part);
            assert_damaged(&zip(&moved)?, &format!("{name:?} is not in its place"))?;
        }
        let mut more = parts.clone();
        more.insert(at + 1, ("preview\u{1b}.jpg".to_owned(), Vec::new()));
        assert_damaged(&zip(&more)?, "unexpected entry, \"preview\\u{1b}.jpg\"")?;
    }
    assert_damaged(
        &zip_with(&parts, CompressionMethod::DEFLATE)?,
        "\"project.toml\" is compressed",
    )?;
    Ok(())
}

#[test]
fn test_read_refuses_a_broken_structure() -> Result<(), Box<dyn Error>> {
    let good = write(&project()?)?;
    let records = list_records(&good);
    let changed = |changes: &[(usize, &[u8])]| {
        let mut file = good.clone();
        for (at, bytes) in changes {
            file[*at..at + bytes.len()].copy_from_slice(bytes);
        }
        file
    };
    // Where the list keeps an entry's method, checksum, sizes and place.
    let (method, checksum, packed, size, place) = (10, 16, 20, 24, 42);
    let [_, values, metadata, ..] = records[..] else {
        return Err("too few entries".into());
    };
    assert_damaged(&changed(&[(metadata + method, &[8])]), "is compressed")?;
    assert_damaged(&changed(&[(metadata + 8, &[9])]), "is encrypted")?;
    assert_damaged(
        &changed(&[(metadata + checksum, &[1; 4])]),
        "checksum is wrong",
    )?;
    assert_damaged(
        &changed(&[(metadata + size, &[1; 4])]),
        "two different sizes",
    )?;
    for huge in [0xffff_fffe_u32, 0x7fff_ffff, 100_000] {
        let huge = huge.to_le_bytes();
        let changes = [(metadata + packed, &huge[..]), (metadata + size, &huge)];
        assert_damaged(&changed(&changes), "overlaps something else")?;
    }
    for smaller in [0_u32, 2] {
        let smaller = smaller.to_le_bytes();
        let changes = [
            (metadata + packed, &smaller[..]),
            (metadata + size, &smaller),
        ];
        assert_damaged(&changed(&changes), "checksum is wrong")?;
        let changes = [(values + packed, &smaller[..]), (values + size, &smaller)];
        assert_damaged(&changed(&changes), "wrong size for its sensor")?;
    }
    // Two entries in the same place, which makes their names differ, or reaches into the one before.
    let first = good[values + place..][..4].to_vec();
    assert_damaged(
        &changed(&[(metadata + place, &first)]),
        "is not where the list of entries says",
    )?;
    assert_damaged(
        &changed(&[(metadata + place, &[0xf0; 4])]),
        "is not where the list of entries says",
    )?;
    let mut size_to_end = u32::from_le_bytes(good[values + size..][..4].try_into()?);
    size_to_end += 40;
    let longer = size_to_end.to_le_bytes();
    let changes = [(values + packed, &longer[..]), (values + size, &longer)];
    assert_damaged(
        &changed(&changes),
        "\"metadata.toml\" overlaps something else",
    )?;
    assert_damaged(&[&good[..], b"x"].concat(), "something follows its end")?;
    Ok(())
}

#[test]
fn test_read_refuses_every_truncated_file() -> Result<(), Box<dyn Error>> {
    let file = write(&project()?)?;
    for length in 0..file.len() {
        let error = refusal(&file[..length]).map_err(|_| format!("{length} bytes"))?;
        assert!(matches!(
            error,
            ProjectError::NotAProject | ProjectError::Damaged(_)
        ));
    }
    Ok(())
}

#[test]
fn test_read_never_takes_a_changed_byte_for_the_photo() -> Result<(), Box<dyn Error>> {
    let original = project()?;
    let file = write(&original)?;
    let mut refused = 0;
    for at in 0..file.len() {
        for value in [0x00, 0xff, file[at] ^ 0x01, file[at] ^ 0x20] {
            let mut changed = file.clone();
            changed[at] = value;
            if value == file[at] {
                continue;
            }
            match read_bytes(&changed) {
                // A time or another detail of the archive that does not matter.
                Ok(found) => assert_same(&found, &original),
                Err(_) => refused += 1,
            }
        }
    }
    assert!(refused > file.len() * 3, "{refused} of {}", file.len());
    Ok(())
}

#[test]
fn test_read_survives_changes_with_the_right_checksum() -> Result<(), Box<dyn Error>> {
    let mut project = project()?;
    project.metadata.fields.truncate(8);
    let parts = parts(&project)?;
    let mut developed = 0;
    for (part, (name, content)) in parts.iter().enumerate() {
        for at in 0..content.len() {
            // The other entries hold nothing to compute with.
            let computes = matches!(name.as_str(), "project.toml" | "edits.toml");
            let others: &[u8] = if computes { b"9-e" } else { b"" };
            for value in others.iter().copied().chain([content[at] ^ 0x01]) {
                let mut changed = parts.clone();
                changed[part].1[at] = value;
                let Ok(found) = read_bytes(&zip(&changed)?) else {
                    continue;
                };
                // Whatever is accepted must be safe to develop.
                if found.sensor != project.sensor || found.state != project.state {
                    let image =
                        develop(&found.sensor, &found.state.sensor_stage, &Workers::all())?.image;
                    let image = found.state.chain.apply(image, &Workers::all())?;
                    let finite = image
                        .image()
                        .pixels()
                        .iter()
                        .flatten()
                        .all(|v| v.is_finite());
                    assert!(finite, "{name}, byte {at} as {value}");
                    developed += 1;
                }
            }
        }
    }
    assert!(developed > 500, "{developed}");
    Ok(())
}

/// The project with this text in one entry replaced, and the checksum made right again.
fn with(entry: &str, from: &str, to: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut parts = parts(&project()?)?;
    let part = parts.iter_mut().find(|(name, _)| name == entry);
    let (_, content) = part.ok_or("no such entry")?;
    let text = String::from_utf8(content.clone())?;
    assert!(text.contains(from), "{from}");
    *content = text.replacen(from, to, 1).into_bytes();
    zip(&parts)
}

#[test]
fn test_read_refuses_sensor_values_that_cannot_be_used() -> Result<(), Box<dyn Error>> {
    let change = |from, to| with("project.toml", from, to);
    for (from, to, problem) in [
        ("width = 13\n", "width = 4294967295\n", "impossibly large"),
        ("height = 11\n", "height = 4294967295\n", "impossibly large"),
        ("width = 13\n", "width = 14\n", "wrong size for its sensor"),
        // As many values, but the picture does not fit.
        ("width = 13\nheight = 11", "width = 11\nheight = 13", "crop"),
        ("top = 1,", "top = 4294967295,", "crop"),
        ("width = 10,", "width = 2,", "crop"),
        ("[[1000,", "[[16382,", "black level"),
        ("white_level = 16382", "white_level = 1035", "black level"),
        ("red = 349.1", "red = 0", "white balance"),
        ("red = 349.1", "red = 1e39", "white balance"),
        ("red = 349.1", "red = 1e-9", "white balance"),
        ("_push = 1.72", "_push = nan", "dynamic range push"),
        ("_push = 1.72", "_push = 10.1", "dynamic range push"),
        ("room = 1.71", "room = inf", "highlight room"),
        ("{ width = 16,", "{ width = 0,", "aspect ratio"),
    ] {
        assert_damaged(&change(from, to)?, problem)?;
    }
    Ok(())
}

#[test]
fn test_read_develops_the_most_extreme_sensor_values() -> Result<(), Box<dyn Error>> {
    // A pixel can read 65535 when the sensor is full at 1, and one color can be amplified 65536 times.
    let mut description = description::tests::example()?;
    let calibration = &mut description.calibration;
    calibration.black_levels = Default::default();
    calibration.white_level = 1;
    calibration.dynamic_range_push = 10.0;
    calibration.highlight_room = -10.0;
    calibration.white_balance.red = 65_536.0;
    calibration.white_balance.green = 1.0;
    calibration.white_balance.blue = 1.0;
    let mut project = project()?;
    project.sensor = description::tests::sensor(&description)?.into();
    let found = read_bytes(&write(&project)?)?;
    assert_eq!(found.sensor, project.sensor);
    for stage in [SensorStage::default(), project.state.sensor_stage] {
        let image = develop(&found.sensor, &stage, &Workers::all())?.image;
        assert!(
            image
                .image()
                .pixels()
                .iter()
                .flatten()
                .all(|v| v.is_finite())
        );
    }
    Ok(())
}

#[test]
fn test_read_says_when_the_project_needs_a_newer_cahun() -> Result<(), Box<dyn Error>> {
    let mut parts = parts(&project()?)?;
    parts[0].1 = b"format_version = 2\n[later]\n".to_vec();
    // Its other entries may be anything.
    parts[1].0 = "sensor_values_packed".to_owned();
    parts.swap(2, 3);
    let error = refusal(&zip(&parts)?)?;
    assert!(
        matches!(&error, ProjectError::NewerFormat(version) if version == "2"),
        "{error}"
    );
    Ok(())
}

#[test]
fn test_read_lists_every_mistake_in_the_state() -> Result<(), Box<dyn Error>> {
    let text = "[sensor_stage]\nmagic = 1\nnoise_reduction = { version = 9 }\n\
        [[edit]]\ntype = \"bloom\"\n[[edit]]\ntype = \"exposure\"\nversion = 2\n\
        [[edit]]\ntype = \"exposure\"\nstops = 9\nenabled = 1\n";
    let mut parts = parts(&project()?)?;
    let last = parts.len() - 1;
    parts[last].1 = text.as_bytes().to_vec();
    let error = refusal(&zip(&parts)?)?;
    let ProjectError::Mistakes(mistakes) = &error else {
        return Err(format!("{error}").into());
    };
    let lines: Vec<usize> = mistakes.iter().map(|mistake| mistake.line).collect();
    assert_eq!(lines, [2, 3, 5, 8, 11, 12]);
    assert!(
        error
            .to_string()
            .contains("\nline 5: edit 1: \"type\" is \"bloom\"")
    );

    // Damage elsewhere is reported instead, as the project cannot be opened even without the edits.
    parts[1].1.pop();
    assert_damaged(&zip(&parts)?, "wrong size")?;

    for (text, problem) in [("x = [", "line 1: not valid TOML"), ("\n\u{0}", "line 2")] {
        parts = self::parts(&project()?)?;
        parts[last].1 = text.as_bytes().to_vec();
        let error = refusal(&zip(&parts)?)?.to_string();
        assert!(error.contains(problem), "{error}");
    }
    parts[last].1 = "[[edit]]\n".repeat(MAX_EDITS + 1).into_bytes();
    assert!(matches!(
        refusal(&zip(&parts)?)?,
        ProjectError::TooMuch(TOO_MANY_EDITS)
    ));
    parts[last].1 = vec![b' '; preset::MAX_FILE_BYTES as usize + 1];
    assert_damaged(&zip(&parts)?, "\"edits.toml\" is too large")?;
    Ok(())
}

#[test]
fn test_read_checks_only_the_name_and_time_of_a_snapshot() -> Result<(), Box<dyn Error>> {
    let change = |from, to| with("snapshots/0001.toml", from, to);
    read_bytes(&change("magic = 3", "magic = [3, {}]")?)?;
    for (from, to, problem) in [
        (
            "\"bloom\"",
            "\"bloom",
            "snapshots/0001.toml: this is not valid TOML",
        ),
        ("name = ", "title = ", "its name"),
        ("name = \"caf\u{e9}\"", "name = 1", "its name"),
        ("time = ", "date = ", "its time"),
        ("+13:45", "", "its time"),
        ("2027-01-02T03:04:05+13:45", "2027-01-02", "its time"),
        (
            "2027-01-02T03:04:05+13:45",
            "\"2027-01-02T03:04:05Z\"",
            "its time",
        ),
        // No such day, hour or offset.
        ("2027-01-02T", "2027-02-30T", "not valid TOML"),
        ("T03:04", "T24:04", "not valid TOML"),
        ("+13:45", "+99:45", "not valid TOML"),
        ("time = 2027", "time = 12027", "not valid TOML"),
        (
            "time = ",
            "name = 'twice'\ntime = ",
            "snapshots/0001.toml: this is not valid TOML",
        ),
    ] {
        assert_damaged(&change(from, to)?, problem)?;
    }
    Ok(())
}

#[test]
fn test_write_project_writes_nothing_that_could_not_be_read() -> Result<(), Box<dyn Error>> {
    let exposure = Edit::new(EditKind::Exposure(Exposure::new(1, -0.1)?));
    let field = Field {
        place: Place::Unaccounted,
        identifier: "bytes from 0".to_owned(),
        name: None,
        value: Value::Data(vec![1; metadata::MAX_BYTES as usize / 2]),
    };
    let (mut edits, mut fields, mut snapshots) = (project()?, project()?, project()?);
    edits.state.chain.edits = vec![exposure.clone(); MAX_EDITS + 1];
    fields.metadata.fields.push(field);
    let many = format!("{SNAPSHOT}{}", "\n".repeat(1_000_000));
    let ten = (8..18).map(|number| take_snapshot(number, many.clone()));
    let ten = Snapshots::new(ten.collect::<Result<_, _>>()?);
    snapshots.snapshots = ten.ok_or("out of order")?;
    // A name can make a single one too large.
    let mut long_name = project()?;
    let name = "n".repeat(snapshot::MAX_BYTES as usize);
    assert!(long_name.snapshots.rename(7, &name));
    for project in [&edits, &fields, &snapshots, &long_name] {
        let mut file = Vec::new();
        let result = write_project(project, &mut file);
        assert!(matches!(result, Err(ProjectError::TooMuch(_))));
        assert!(file.is_empty());
    }
    let mut parts = parts(&project()?)?;
    for number in 8..18 {
        let content = many.clone().into_bytes();
        let at = parts.len() - 1;
        parts.insert(at, (EntryName::Snapshot(number).path(), content));
    }
    let error = refusal(&zip(&parts)?)?;
    assert!(matches!(error, ProjectError::TooMuch(snapshot::TOO_MANY)));
    edits.state.chain.edits.pop();
    assert_eq!(read_bytes(&write(&edits)?)?.state, edits.state);
    Ok(())
}

/// Accepts some bytes and then has no more room.
struct Full(usize);

impl Write for Full {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let count = bytes.len().min(self.0);
        self.0 -= count;
        match count {
            0 if !bytes.is_empty() => Err(std::io::ErrorKind::StorageFull.into()),
            _ => Ok(count),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn test_write_project_reports_every_failure_to_write() -> Result<(), Box<dyn Error>> {
    let project = project()?;
    let length = write(&project)?.len();
    for room in (0..length).step_by(7).chain([length - 1]) {
        let result = write_project(&project, Full(room));
        assert!(
            matches!(&result, Err(ProjectError::Write(e)) if e.kind() == std::io::ErrorKind::StorageFull),
            "{room}: {result:?}"
        );
    }
    Ok(write_project(&project, Full(length))?)
}

#[test]
fn test_read_project_leaves_the_file_unchanged() -> Result<(), Box<dyn Error>> {
    let folder = TemporaryFolder::new()?;
    let path = folder.path().join("photo.cahun");
    let original = project()?;
    let file = write(&original)?;
    std::fs::write(&path, &file)?;
    assert_same(&read_project(&path)?, &original);
    assert!(std::fs::read(&path)? == file);
    assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
    Ok(())
}

#[test]
fn test_read_project_rejects_other_things() -> Result<(), Box<dyn Error>> {
    let folder = TemporaryFolder::new()?;
    let result = read_project(folder.path());
    assert!(matches!(result, Err(ProjectError::NotAFile)));
    let path = folder.path().join("photo.cahun");
    assert!(matches!(read_project(&path), Err(ProjectError::Read(_))));
    for content in [&b""[..], b"not a project", &test_files::raw::raf()] {
        std::fs::write(&path, content)?;
        let result = read_project(&path);
        assert!(matches!(result, Err(ProjectError::NotAProject)));
    }
    Ok(())
}
