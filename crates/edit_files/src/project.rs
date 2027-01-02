//! A whole project: reading and writing its entries. `docs/architecture/projects.md` "Project layout"
//! describes them.

use std::borrow::Cow;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;
use editor_core::snapshot::{Kept, LocalTime, Snapshot, Snapshots};
use editor_core::state::State;
use rawzip::{FileReader, ReaderAt};

use crate::archive::{Archive, ArchiveWriter, EntryName, MAX_FILE_BYTES, TOO_LARGE};
use crate::description::{MAX_VALUES, read_description, write_description};
use crate::error::{Mistake, ProjectError};
use crate::known::Known;
use crate::metadata::{self, read_metadata, write_metadata};
use crate::preset::{self, KNOWN, Layout, MAX_EDITS, UpdatedState, check_state};
use crate::snapshot::{
    self, STATE_TOO_LARGE, TOO_MANY_EDITS, can_keep, check_contents, content, state_error,
    take_snapshot,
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

/// What is faulty in the current state of a project, which includes edits, settings and versions that this Cahun does not
/// know.
#[derive(Debug, Clone, PartialEq)]
pub struct Faults {
    /// All mistakes, in the order of their lines. There is at least one.
    pub mistakes: Vec<Mistake>,
    /// The state with current versions in place of those that were removed. `None` if that is no different from the state
    /// without what is faulty.
    pub updated: Option<UpdatedState>,
    /// The state as the file has it, word for word. A snapshot has to keep it ([`Kept::Loaded`]) before the project is
    /// saved in any other state. There is room for that.
    pub text: Arc<str>,
}

/// A project that was read, without what is faulty in its current state.
pub struct CheckedProject {
    pub project: Project,
    /// All mistakes in the state, and the state with current versions in place of removed ones.
    pub mistakes: Vec<Mistake>,
    pub updated: Option<UpdatedState>,
    /// The state as the file has it.
    pub text: Arc<str>,
}

impl CheckedProject {
    /// The project, and what is faulty in it.
    ///
    /// # Errors
    ///
    /// When something is, and no snapshot can keep the state as it is, so that going on without the faults would lose them.
    pub fn with_faults(self) -> Result<(Project, Option<Faults>), ProjectError> {
        let Self {
            project,
            mistakes,
            updated,
            text,
        } = self;
        if mistakes.is_empty() {
            return Ok((project, None));
        }
        let faults = Faults {
            mistakes,
            updated,
            text,
        };
        if let Some(why) = why_not_kept(&project, &faults) {
            let mistakes = faults.mistakes;
            return Err(ProjectError::CannotKeep { why, mistakes });
        }
        Ok((project, Some(faults)))
    }
}

/// Why this project cannot be saved with a snapshot of its state as it was read, if anything is in the way.
fn why_not_kept(project: &Project, faults: &Faults) -> Option<&'static str> {
    if !can_keep(&faults.text) {
        return Some(
            "it has the name \"name\" or \"time\" outside its tables, where a snapshot has its own",
        );
    }
    let mut snapshots = project.snapshots.clone();
    if snapshots.is_full() {
        return Some("it has 9999 snapshots already, the most a project may have");
    }
    // The longest name and any time.
    let kept = Kept::Loaded(Arc::clone(&faults.text));
    snapshots.add_kept(Snapshot::IGNORED, LocalTime::default(), kept);
    let updated = faults.updated.as_ref().map(|updated| &updated.state);
    let mut states = updated.into_iter().chain([&project.state]);
    states.find_map(|state| match Entries::new(project, state, &snapshots) {
        Err(ProjectError::TooMuch(problem)) => Some(problem),
        _ => None,
    })
}

/// Reads the project at `path`, which is never changed.
///
/// # Errors
///
/// When the file cannot be read, is no project, is damaged, or needs a newer Cahun. When only the current state
/// has mistakes, which includes edits, settings and versions that this Cahun does not know, all of them are listed.
pub fn read_project(path: &Path) -> Result<Project, ProjectError> {
    let checked = check_project(path, &KNOWN)?;
    if checked.mistakes.is_empty() {
        Ok(checked.project)
    } else {
        Err(ProjectError::Mistakes(checked.mistakes))
    }
}

/// Reads the project at `path` as a Cahun does that has these edits and versions, and leaves out what is faulty in its
/// current state. An error if anything else is wrong.
pub fn check_project(path: &Path, known: &Known) -> Result<CheckedProject, ProjectError> {
    // Checked before opening, which would wait forever on a named pipe.
    if !std::fs::metadata(path)
        .map_err(ProjectError::Read)?
        .is_file()
    {
        return Err(ProjectError::NotAFile);
    }
    let file = File::open(path).map_err(ProjectError::Read)?;
    let length = file.metadata().map_err(ProjectError::Read)?.len();
    read(FileReader::from(file), length, known)
}

/// Reads the project in this file of `length` bytes.
fn read(file: impl ReaderAt, length: u64, known: &Known) -> Result<CheckedProject, ProjectError> {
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
    let text = entries.text(EntryName::State, preset::MAX_FILE_BYTES)?;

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
    let checked = check_state(text.as_bytes(), Layout::Project, known).map_err(state_error)?;
    Ok(CheckedProject {
        project: Project {
            sensor: Arc::new(sensor),
            metadata,
            snapshots,
            state: checked.state,
        },
        mistakes: checked.mistakes,
        updated: checked.updated,
        text: text.into(),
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
    Entries::new(project, state, snapshots)?.write(out)
}

/// Writes this project like [`write_project`], but with this text for its state.
pub fn write_with_text(project: &Project, text: &str, out: impl Write) -> Result<(), ProjectError> {
    Entries::with_text(project, text.to_owned(), &project.snapshots)?.write(out)
}

/// What a project's file is to hold. It is all within the limits.
struct Entries<'a> {
    description: String,
    /// The sensor values.
    values: &'a [u16],
    metadata: String,
    /// The snapshots, with their numbers.
    snapshots: Vec<(u16, Cow<'a, str>)>,
    state: String,
}

impl<'a> Entries<'a> {
    /// Those of this project with this state and these snapshots. [`ProjectError::TooMuch`] if that is over a limit.
    fn new(
        project: &'a Project,
        state: &State,
        snapshots: &'a Snapshots,
    ) -> Result<Self, ProjectError> {
        if state.chain.edits.len() > MAX_EDITS {
            return Err(ProjectError::TooMuch(TOO_MANY_EDITS));
        }
        let state = write_state(state, &project.sensor.calibration().layout);
        Self::with_text(project, state, snapshots)
    }

    /// The same with this text for the state.
    fn with_text(
        project: &'a Project,
        state: String,
        snapshots: &'a Snapshots,
    ) -> Result<Self, ProjectError> {
        let Project {
            sensor, metadata, ..
        } = project;
        let layout = &sensor.calibration().layout;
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
        Ok(Self {
            description,
            values,
            metadata,
            snapshots,
            state,
        })
    }

    /// Writes them to `out` as an archive.
    fn write(self, out: impl Write) -> Result<(), ProjectError> {
        let mut archive = ArchiveWriter::new(out);
        archive.add(EntryName::Description, [self.description])?;
        let chunks = self.values.chunks(CHUNK_VALUES).map(|values| {
            let bytes = values.iter().flat_map(|value| value.to_le_bytes());
            bytes.collect::<Vec<u8>>()
        });
        archive.add(EntryName::SensorValues, chunks)?;
        archive.add(EntryName::Metadata, [self.metadata])?;
        for (number, content) in &self.snapshots {
            archive.add(EntryName::Snapshot(*number), [content.as_bytes()])?;
        }
        archive.add(EntryName::State, [self.state])?;
        archive.finish()
    }
}

#[cfg(test)]
pub mod tests;
