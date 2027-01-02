//! A whole project: reading and writing its entries. `docs/architecture/projects.md` "Project layout"
//! describes them.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;
use editor_core::state::State;
use rawzip::{FileReader, ReaderAt};
use toml::de::{DeTable, DeValue};

use crate::archive::{Archive, ArchiveWriter, EntryName, MAX_FILE_BYTES, TOO_LARGE};
use crate::description::{MAX_VALUES, read_description, write_description};
use crate::error::{PresetError, ProjectError};
use crate::metadata::{self, read_metadata, write_metadata};
use crate::preset::{self, Layout, MAX_EDITS, parse_state};
use crate::state::write_state;
use crate::text::count_separators;

/// The most bytes of `project.toml`, which has about 1 KB.
const MAX_DESCRIPTION_BYTES: u64 = 1 << 16;

/// The most bytes of a snapshot: the largest state, and as much again for its name.
const MAX_SNAPSHOT_BYTES: u64 = 2 * preset::MAX_FILE_BYTES;

/// The most separators in all snapshots together, which limit the memory that checking them takes. A snapshot of the
/// starting chain has about 120.
const MAX_SNAPSHOT_SEPARATORS: usize = 10_000_000;

/// How many sensor values are written at once.
const CHUNK_VALUES: usize = 1 << 15;

const TOO_MANY_SNAPSHOTS: &str = "its snapshots together hold more than a project may";
const TOO_MANY_EDITS: &str = "it has more than 1,000 edits, the most a project may have";
const STATE_TOO_LARGE: &str =
    "its edits and settings take more than 1 MiB, the most a project may have";

/// A photo with everything needed to go on editing it without its raw file.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// What the camera's sensor recorded.
    pub sensor: Arc<SensorValues>,
    /// Everything the raw file says about the photo.
    pub metadata: Metadata,
    /// The snapshots, in their order.
    pub snapshots: Vec<Snapshot>,
    /// The current state.
    pub state: State,
}

/// A named copy of a project's state, word for word as it is in the file. What it holds may be wrong or unknown to
/// this Cahun, which matters only once it is restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    number: u16,
    content: String,
}

/// Reads the project at `path`, which is never changed.
///
/// # Errors
///
/// When the file cannot be read, is no project, is damaged, or needs a newer Cahun. When only the current state
/// has mistakes, which includes edits, settings and versions that this Cahun does not know, all of them are listed.
pub fn read_project(path: &Path) -> Result<Project, ProjectError> {
    // Checked before opening, which would wait forever on a named pipe.
    if !std::fs::metadata(path)
        .map_err(ProjectError::Read)?
        .is_file()
    {
        return Err(ProjectError::NotAFile);
    }
    let file = File::open(path).map_err(ProjectError::Read)?;
    let length = file.metadata().map_err(ProjectError::Read)?.len();
    read(FileReader::from(file), length)
}

/// Reads the project in this file of `length` bytes.
fn read(file: impl ReaderAt, length: u64) -> Result<Project, ProjectError> {
    let archive = Archive::open(file, length)?;
    let description = read_description(&archive.description(MAX_DESCRIPTION_BYTES)?)?;
    let entries = archive.entries()?;
    let metadata = entries.text(EntryName::Metadata, metadata::MAX_BYTES)?;
    let metadata = read_metadata(&metadata)?;
    let snapshots = entries.snapshots().into_iter().map(|number| {
        let content = entries.text(EntryName::Snapshot(number), MAX_SNAPSHOT_BYTES)?;
        Ok(Snapshot { number, content })
    });
    let snapshots = snapshots.collect::<Result<Vec<_>, ProjectError>>()?;
    check_total(&snapshots)?;
    for Snapshot { number, content } in &snapshots {
        check_snapshot(content).map_err(|problem| {
            let name = EntryName::Snapshot(*number).path();
            ProjectError::Damaged(format!("{name}: {problem}"))
        })?;
    }
    let state = entries.text(EntryName::State, preset::MAX_FILE_BYTES)?;

    let count = description.width.checked_mul(description.height);
    let count = count.filter(|count| *count <= MAX_VALUES);
    let count =
        count.ok_or_else(|| ProjectError::Damaged("its sensor is impossibly large".to_owned()))?;
    let values = entries.sensor_values(count)?;
    let sensor = SensorValues::new(
        values,
        description.width,
        description.crop,
        description.calibration,
    )
    .map_err(|error| ProjectError::Damaged(error.to_string()))?;

    // Last, so that its mistakes are only reported for a project that is otherwise whole.
    let state = parse_state(state.as_bytes(), Layout::Project).map_err(|error| match error {
        PresetError::Mistakes(mistakes) => ProjectError::Mistakes(mistakes),
        PresetError::TooManyEdits => ProjectError::TooMuch(TOO_MANY_EDITS),
        // The others are about files, and about the size, which was checked.
        other => ProjectError::Damaged(other.to_string()),
    })?;
    Ok(Project {
        sensor: Arc::new(sensor),
        metadata,
        snapshots,
        state,
    })
}

/// Checks that these snapshots do not hold too much together.
fn check_total(snapshots: &[Snapshot]) -> Result<(), ProjectError> {
    let separators = snapshots.iter().map(|s| count_separators(&s.content));
    if separators.sum::<usize>() > MAX_SNAPSHOT_SEPARATORS {
        return Err(ProjectError::TooMuch(TOO_MANY_SNAPSHOTS));
    }
    Ok(())
}

/// Checks what every snapshot must have: a name, and a time with its offset from UTC. Gives what is wrong.
fn check_snapshot(content: &str) -> Result<(), &'static str> {
    let file = DeTable::parse(content).map_err(|_| "this is not valid TOML")?;
    let get = |name| file.get_ref().get(name).map(|value| value.get_ref());
    if !matches!(get("name"), Some(DeValue::String(_))) {
        return Err("its name is missing or not a text");
    }
    let whole = |time: &&DeValue<'_>| {
        let time = time.as_datetime();
        time.is_some_and(|t| t.date.is_some() && t.time.is_some() && t.offset.is_some())
    };
    if get("time").filter(whole).is_none() {
        return Err("its time is missing or not a date and time with an offset from UTC");
    }
    Ok(())
}

/// Writes this project to `out`. The same project always gives the same bytes.
///
/// # Errors
///
/// When `out` cannot be written, or the project has more than [`read_project`] would accept. In the second case
/// nothing was written.
pub fn write_project(project: &Project, out: impl Write) -> Result<(), ProjectError> {
    write_with(project, &project.state, out)
}

/// Writes this project like [`write_project`], but with `state` in place of its own.
pub fn write_with(project: &Project, state: &State, out: impl Write) -> Result<(), ProjectError> {
    let Project {
        sensor,
        metadata,
        snapshots,
        ..
    } = project;
    if state.chain.edits.len() > MAX_EDITS {
        return Err(ProjectError::TooMuch(TOO_MANY_EDITS));
    }
    let state = write_state(state, &sensor.calibration().layout);
    if state.len() as u64 > preset::MAX_FILE_BYTES {
        return Err(ProjectError::TooMuch(STATE_TOO_LARGE));
    }
    let values = sensor.values();
    if values.len() > MAX_VALUES {
        return Err(ProjectError::TooMuch(
            "the photo's sensor has more pixels than a project may hold",
        ));
    }
    check_total(snapshots)?;
    let description = write_description(sensor);
    let metadata = write_metadata(metadata)?;
    let snapshot_bytes: usize = snapshots.iter().map(|s| s.content.len()).sum();
    let content =
        description.len() + 2 * values.len() + metadata.len() + snapshot_bytes + state.len();
    // What the archive adds for each entry is at most this.
    let entries = 1000 * (4 + snapshots.len());
    if (content + entries) as u64 > MAX_FILE_BYTES {
        return Err(ProjectError::TooMuch(TOO_LARGE));
    }

    let mut archive = ArchiveWriter::new(out);
    archive.add(EntryName::Description, [description])?;
    let chunks = values.chunks(CHUNK_VALUES).map(|values| {
        let bytes = values.iter().flat_map(|value| value.to_le_bytes());
        bytes.collect::<Vec<u8>>()
    });
    archive.add(EntryName::SensorValues, chunks)?;
    archive.add(EntryName::Metadata, [metadata])?;
    for Snapshot { number, content } in snapshots {
        archive.add(EntryName::Snapshot(*number), [content])?;
    }
    archive.add(EntryName::State, [state])?;
    archive.finish()
}

#[cfg(test)]
pub mod tests;
