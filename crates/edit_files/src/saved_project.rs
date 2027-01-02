//! A project on a disk, and saving it. Whatever goes wrong, its file is the old project or the whole new one.
//! `docs/architecture/projects.md` "Protecting the saved project" has the rules.

use std::fmt;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use editor_core::snapshot::Snapshots;
use editor_core::state::State;

use crate::disk::{
    Differences, Disk, Existing, PlaceError, Seen, SystemDisk, Temporary, project_path,
};
use crate::error::{ProjectError, SaveError};
use crate::project::{Project, read_project, write_project, write_with};

/// An open project and its file.
pub struct SavedProject {
    /// Where the user opened or put it, which may be a link.
    path: PathBuf,
    /// The file itself.
    target: PathBuf,
    /// What the file holds.
    project: Project,
    /// What the file looked like when it was last read or written here.
    left: Seen,
    disk: Arc<dyn Disk>,
}

/// Leaves out the metadata, which can be private.
impl fmt::Debug for SavedProject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("SavedProject");
        out.field("path", &self.path).finish_non_exhaustive()
    }
}

impl SavedProject {
    /// Opens the project at `path`, and writes nothing.
    ///
    /// # Errors
    ///
    /// Those of [`read_project`].
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        Self::open_on(Arc::new(SystemDisk), path)
    }

    fn open_on(disk: Arc<dyn Disk>, path: &Path) -> Result<Self, ProjectError> {
        let is_link = std::fs::symlink_metadata(path)
            .map_err(ProjectError::Read)?
            .is_symlink();
        let target = if is_link {
            std::fs::canonicalize(path)
        } else {
            std::path::absolute(path)
        };
        let target = target.map_err(ProjectError::Read)?;
        // Taken first, so that a change while the file is read is noticed.
        let left = Seen::at(&target).map_err(ProjectError::Read)?;
        let project = read_project(&target)?;
        let gone = || ProjectError::Read(std::io::ErrorKind::NotFound.into());
        Ok(Self {
            path: path.to_owned(),
            target,
            project,
            left: left.ok_or_else(gone)?,
            disk,
        })
    }

    /// Saves a new project beside the raw file `raw`, under its name or the next free one.
    ///
    /// # Errors
    ///
    /// [`ProjectError::Write`] when the folder does not take it, and [`ProjectError::TooMuch`] when the photo does
    /// not fit in a project. No file is left behind.
    pub fn create_beside(raw: &Path, project: Project) -> Result<Self, ProjectError> {
        Self::create_beside_on(Arc::new(SystemDisk), raw, project)
    }

    fn create_beside_on(
        disk: Arc<dyn Disk>,
        raw: &Path,
        project: Project,
    ) -> Result<Self, ProjectError> {
        let mut number = 1;
        loop {
            let path = project_path(raw, number);
            // Spares writing a file for a name that is taken anyway.
            if std::fs::symlink_metadata(&path).is_err() {
                match Self::create(Arc::clone(&disk), &path, project.clone(), Existing::Keep) {
                    Err(ProjectError::AlreadyExists) => {}
                    result => return result,
                }
            }
            number += 1;
        }
    }

    /// Saves a new project at `path`. What is there already is replaced only as `existing` says.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or the name is taken. What was there stays, and no other file is left behind.
    pub fn create_at(
        path: &Path,
        project: Project,
        existing: Existing<'_>,
    ) -> Result<Self, ProjectError> {
        Self::create(Arc::new(SystemDisk), path, project, existing)
    }

    /// Saves this project with this state and these snapshots at `path`, like [`create_at`](Self::create_at). The file that it had stays
    /// as it is.
    ///
    /// # Errors
    ///
    /// Those of [`create_at`](Self::create_at).
    pub fn save_elsewhere(
        &self,
        path: &Path,
        state: &State,
        snapshots: &Snapshots,
        existing: Existing<'_>,
    ) -> Result<Self, ProjectError> {
        let project = Project {
            state: state.clone(),
            snapshots: snapshots.clone(),
            ..self.project.clone()
        };
        Self::create(Arc::clone(&self.disk), path, project, existing)
    }

    fn create(
        disk: Arc<dyn Disk>,
        path: &Path,
        project: Project,
        existing: Existing<'_>,
    ) -> Result<Self, ProjectError> {
        let target = std::path::absolute(path).map_err(ProjectError::Write)?;
        let (file, left) = write_new(
            &*disk,
            &target,
            &project,
            &project.state,
            &project.snapshots,
        )?;
        let placed = file.rename_over(&*disk, &target, existing);
        placed.map_err(|error| match error {
            PlaceError::AlreadyExists => ProjectError::AlreadyExists,
            PlaceError::Changed => ProjectError::Replaced,
            PlaceError::Write(error) => ProjectError::Write(error),
        })?;
        Ok(Self {
            path: path.to_owned(),
            target,
            project,
            left,
            disk,
        })
    }

    /// Where the user opened or put the project.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The photo, and the state that was last saved.
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// Saves the project with this state and these snapshots.
    ///
    /// # Errors
    ///
    /// When the file was changed or removed by somebody else, unless `may_replace` says to go on all the same, or
    /// when it cannot be written. The file is then as it was, and no other is left behind.
    pub fn save(
        &mut self,
        state: &State,
        snapshots: &Snapshots,
        may_replace: bool,
    ) -> Result<(), SaveError> {
        let found = Seen::at(&self.target).map_err(ProjectError::Read)?;
        self.left = match found {
            Some(found) => {
                if !may_replace && !self.is_as_left(&found) {
                    return Err(SaveError::Changed);
                }
                self.change(&found, state, snapshots)?
            }
            None if may_replace => {
                let (file, left) =
                    write_new(&*self.disk, &self.target, &self.project, state, snapshots)?;
                let is_free = file.rename_to_free(&*self.disk, &self.target);
                if !is_free.map_err(ProjectError::Write)? {
                    return Err(SaveError::Changed);
                }
                left
            }
            None => return Err(SaveError::Gone),
        };
        self.project.state = state.clone();
        self.project.snapshots = snapshots.clone();
        Ok(())
    }

    /// Whether nobody has changed the file, which now looks like `found`.
    fn is_as_left(&self, found: &Seen) -> bool {
        if (found.length, &found.end) != (self.left.length, &self.left.end) {
            return false;
        }
        // Some disks round times later, and some programs only touch files. Then the whole content decides.
        found.modified == self.left.modified || self.holds_project()
    }

    /// Whether the file has exactly the content that was last saved.
    fn holds_project(&self) -> bool {
        let compare = || -> Result<(), ProjectError> {
            let mut file = File::open(&self.target).map_err(ProjectError::Read)?;
            let mut comparison = Differences::find(&mut file).map_err(ProjectError::Read)?;
            write_project(&self.project, &mut comparison)?;
            comparison.finish().map_err(ProjectError::Read)
        };
        compare().is_ok()
    }

    /// Changes a copy of the file, which looks like `found`, and puts it in the file's place.
    fn change(
        &self,
        found: &Seen,
        state: &State,
        snapshots: &Snapshots,
    ) -> Result<Seen, SaveError> {
        let disk = &*self.disk;
        // A file that is locked or may not be written is left alone. Its copy would be locked too, and could not
        // be deleted again.
        drop(disk.open(&self.target).map_err(ProjectError::Write)?);
        let copy = Temporary::new(folder(&self.target)).map_err(ProjectError::Write)?;
        // The system's own way to copy keeps what it knows about the file, and is instant on some disks. It does
        // neither into a file that exists already.
        disk.copy(&self.target, copy.path())
            .map_err(ProjectError::Write)?;
        let left = fill(
            disk,
            disk.open(copy.path()),
            copy.path(),
            &self.project,
            state,
            snapshots,
        )?;
        // Somebody may have changed it meanwhile.
        match Seen::at(&self.target).map_err(ProjectError::Read)? {
            Some(now) if now == *found => {}
            Some(_) => return Err(SaveError::Changed),
            None => return Err(SaveError::Gone),
        }
        copy.rename(disk, &self.target)
            .map_err(ProjectError::Write)?;
        Ok(left)
    }
}

/// The folder of this file.
fn folder(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}

/// Writes this project with this state and these snapshots to a new file in the folder of `target`, under a temporary name.
fn write_new(
    disk: &dyn Disk,
    target: &Path,
    project: &Project,
    state: &State,
    snapshots: &Snapshots,
) -> Result<(Temporary, Seen), ProjectError> {
    let new = Temporary::new(folder(target)).map_err(ProjectError::Write)?;
    let left = fill(
        disk,
        disk.create(new.path()),
        new.path(),
        project,
        state,
        snapshots,
    )?;
    Ok((new, left))
}

/// Gives this file at `path` the content of this project with this state and these snapshots, writing only what is different, and
/// returns once the disk holds it.
fn fill(
    disk: &dyn Disk,
    file: std::io::Result<File>,
    path: &Path,
    project: &Project,
    state: &State,
    snapshots: &Snapshots,
) -> Result<Seen, ProjectError> {
    let mut file = file.map_err(ProjectError::Write)?;
    let mut out = Differences::replace(disk, &mut file).map_err(ProjectError::Write)?;
    write_with(project, state, snapshots, &mut out)?;
    out.finish().map_err(ProjectError::Write)?;
    disk.flush(&file).map_err(ProjectError::Write)?;
    // Some systems note the time of the last change only then, and some do not rename a file that is open.
    drop(file);
    let gone = || std::io::ErrorKind::NotFound.into();
    let seen = Seen::at(path).and_then(|seen| seen.ok_or_else(gone));
    seen.map_err(ProjectError::Write)
}

#[cfg(test)]
pub mod tests;
