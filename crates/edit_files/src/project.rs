//! A whole project: reading and writing its entries. `docs/architecture/projects.md` "Project layout"
//! describes them.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;
use editor_core::snapshot::Snapshots;
use editor_core::state::State;
use rawzip::{FileReader, ReaderAt};

use crate::archive::{Archive, ArchiveWriter, EntryName, MAX_FILE_BYTES, TOO_LARGE};
use crate::description::{MAX_VALUES, read_description, write_description};
use crate::error::ProjectError;
use crate::metadata::{self, read_metadata, write_metadata};
use crate::preset::{self, Layout, MAX_EDITS, parse_state};
use crate::snapshot::{
    self, STATE_TOO_LARGE, TOO_MANY_EDITS, check_contents, content, state_error, take_snapshot,
};
use crate::state::write_state;

/// The most bytes of `project.toml`, which has about 1 KB.
const MAX_DESCRIPTION_BYTES: u64 = 1 << 16;

/// How many sensor values are written at once.
const CHUNK_VALUES: usize = 1 << 15;

/// A photo with everything needed to go on editing it without its raw file.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    /// What the camera's sensor recorded.
    pub sensor: Arc<SensorValues>,
    /// Everything the raw file says about the photo.
    pub metadata: Metadata,
    /// The snapshots, in their order.
    pub snapshots: Snapshots,
    /// The current state.
    pub state: State,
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
    let contents = entries.snapshots().into_iter().map(|number| {
        let content = entries.text(EntryName::Snapshot(number), snapshot::MAX_BYTES)?;
        Ok((number, content))
    });
    let contents = contents.collect::<Result<Vec<_>, ProjectError>>()?;
    check_contents(contents.iter().map(|(_, content)| content.as_str()))?;
    let snapshots = contents.into_iter().map(|(number, content)| {
        take_snapshot(number, content).map_err(|problem| {
            let name = EntryName::Snapshot(number).path();
            ProjectError::Damaged(format!("{name}: {problem}"))
        })
    });
    let snapshots = Snapshots::new(snapshots.collect::<Result<_, _>>()?);
    let snapshots = snapshots
        .ok_or_else(|| ProjectError::Damaged("its snapshots are out of order".to_owned()))?;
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
    let state = parse_state(state.as_bytes(), Layout::Project).map_err(state_error)?;
    Ok(Project {
        sensor: Arc::new(sensor),
        metadata,
        snapshots,
        state,
    })
}

/// Writes this project to `out`. The same project always gives the same bytes.
///
/// # Errors
///
/// When `out` cannot be written, or the project has more than [`read_project`] would accept. In the second case
/// nothing was written.
pub fn write_project(project: &Project, out: impl Write) -> Result<(), ProjectError> {
    write_with(project, &project.state, &project.snapshots, out)
}

/// Writes this project like [`write_project`], but with this state and these snapshots in place of its own.
pub fn write_with(
    project: &Project,
    state: &State,
    snapshots: &Snapshots,
    out: impl Write,
) -> Result<(), ProjectError> {
    let Project {
        sensor, metadata, ..
    } = project;
    let layout = &sensor.calibration().layout;
    if state.chain.edits.len() > MAX_EDITS {
        return Err(ProjectError::TooMuch(TOO_MANY_EDITS));
    }
    let state = write_state(state, layout);
    if state.len() as u64 > preset::MAX_FILE_BYTES {
        return Err(ProjectError::TooMuch(STATE_TOO_LARGE));
    }
    let values = sensor.values();
    if values.len() > MAX_VALUES {
        return Err(ProjectError::TooMuch(
            "the photo's sensor has more pixels than a project may hold",
        ));
    }
    let snapshots = snapshots.all().iter();
    let snapshots = snapshots.map(|snapshot| (snapshot.number(), content(snapshot, layout)));
    let snapshots: Vec<_> = snapshots.collect();
    check_contents(snapshots.iter().map(|(_, content)| &**content))?;
    let description = write_description(sensor);
    let metadata = write_metadata(metadata)?;
    let snapshot_bytes: usize = snapshots.iter().map(|(_, content)| content.len()).sum();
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
    for (number, content) in &snapshots {
        archive.add(EntryName::Snapshot(*number), [content.as_bytes()])?;
    }
    archive.add(EntryName::State, [state])?;
    archive.finish()
}

#[cfg(test)]
pub mod tests;
