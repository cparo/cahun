//! What saving does to files, one operation at a time, so that tests can make each of them fail.

use std::ffi::OsString;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The operations on files that saving needs.
pub trait Disk: fmt::Debug + Send + Sync {
    /// Creates an empty file to read and write. Fails if there is anything at `path`.
    fn create(&self, path: &Path) -> std::io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true).open(path)
    }

    /// Copies a file with everything the system knows about it. `to` must not exist.
    fn copy(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::copy(from, to).map(|_| ())
    }

    /// Opens a file that exists, to read and write it.
    fn open(&self, path: &Path) -> std::io::Result<File> {
        OpenOptions::new().read(true).write(true).open(path)
    }

    /// Writes all of these bytes where the file stands.
    fn write(&self, file: &mut File, bytes: &[u8]) -> std::io::Result<()> {
        file.write_all(bytes)
    }

    /// Returns once the disk holds the file.
    fn flush(&self, file: &File) -> std::io::Result<()> {
        file.sync_all()
    }

    /// Gives the file `from` the name `to`, in place of any file that has it.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }
}

/// The real disk.
#[derive(Debug)]
pub struct SystemDisk;

impl Disk for SystemDisk {}

/// What to do about a file that already has the name of a new one.
#[derive(Clone, Copy)]
pub enum Existing<'a> {
    /// Leave it, and write nothing.
    Keep,
    /// Replace it if this says that it is the right one, which is asked right before. A link is replaced itself, and not
    /// what it points to.
    ReplaceIf(&'a dyn Fn() -> bool),
}

/// Why a new file did not get its name. What was there is as it was.
#[derive(Debug)]
pub enum PlaceError {
    /// The name is taken, and nothing there may be replaced.
    AlreadyExists,
    /// The file there is not the one that may be replaced.
    Changed,
    /// The system did not allow it.
    Write(std::io::Error),
}

/// The name of an unfinished file, which is deleted unless it is renamed.
#[derive(Debug)]
pub struct Temporary {
    path: PathBuf,
    is_renamed: bool,
}

impl Temporary {
    /// A hidden name in `folder` that nothing has and that is unlikely to result in a collision. Copying would
    /// replace a file that gets the same name meanwhile.
    pub fn new(folder: &Path) -> std::io::Result<Self> {
        // The standard library seeds these hashers randomly, and each has another key.
        let [one, other] = [(); 2].map(|()| RandomState::new().hash_one(std::process::id()));
        let path = folder.join(format!(".cahun-save-{one:016x}{other:016x}.tmp"));
        match std::fs::symlink_metadata(&path) {
            Ok(_) => Err(ErrorKind::AlreadyExists.into()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self {
                path,
                is_renamed: false,
            }),
            Err(error) => Err(error),
        }
    }

    /// A new file in `folder` with this content, which the disk holds.
    pub fn with_content(disk: &dyn Disk, folder: &Path, content: &[u8]) -> std::io::Result<Self> {
        let new = Self::new(folder)?;
        let mut file = disk.create(new.path())?;
        disk.write(&mut file, content)?;
        disk.flush(&file)?;
        Ok(new)
    }

    /// Where the file is, or is to be.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Gives the file the name `to`, in place of any file that has it.
    pub fn rename(mut self, disk: &dyn Disk, to: &Path) -> std::io::Result<()> {
        disk.rename(&self.path, to)?;
        self.is_renamed = true;
        // The file is whole under either name. But after a power cut, the disk could still have the old one. Some
        // systems cannot flush a folder, and there is nothing else to do about it.
        let folder = to.parent().map(File::open);
        let _ = folder.map(|folder| folder.and_then(|folder| folder.sync_all()));
        Ok(())
    }

    /// Gives the file the name `to` if nothing has it. Gives whether it did.
    pub fn rename_to_free(self, disk: &dyn Disk, to: &Path) -> std::io::Result<bool> {
        // Renaming would replace a file. Creating an empty one first fails if there is anything there, even if it
        // appeared just now, and keeps the name free from others.
        if let Err(error) = disk.create(to) {
            // For a folder with that name, Windows says only that access is denied.
            let is_taken =
                error.kind() == ErrorKind::AlreadyExists || std::fs::symlink_metadata(to).is_ok();
            return if is_taken { Ok(false) } else { Err(error) };
        }
        let result = self.rename(disk, to);
        if result.is_err() && std::fs::metadata(to).is_ok_and(|file| file.len() == 0) {
            // The empty file from above. The error that matters is the first one.
            let _ = std::fs::remove_file(to);
        }
        result.map(|()| true)
    }

    /// Gives the file the name `to`. What has that name already is replaced only as `existing` says.
    pub fn rename_over(
        self,
        disk: &dyn Disk,
        to: &Path,
        existing: Existing<'_>,
    ) -> Result<(), PlaceError> {
        if let Existing::ReplaceIf(is_right) = existing
            && std::fs::symlink_metadata(to).is_ok()
        {
            if !is_right() {
                return Err(PlaceError::Changed);
            }
            return self.rename(disk, to).map_err(PlaceError::Write);
        }
        match self.rename_to_free(disk, to) {
            Ok(true) => Ok(()),
            Ok(false) => Err(PlaceError::AlreadyExists),
            Err(error) => Err(PlaceError::Write(error)),
        }
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if !self.is_renamed {
            // It may not exist yet.
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The name of a project beside the file `raw`, which may be taken: the first choice for `number` 1, such as
/// `DSCF0001.cahun`, and `DSCF0001-2.cahun` for 2.
pub fn project_path(raw: &Path, number: u32) -> PathBuf {
    let mut name = raw.file_stem().map_or_else(OsString::new, OsString::from);
    if number > 1 {
        name.push(format!("-{number}"));
    }
    name.push(".cahun");
    raw.with_file_name(name)
}

/// What a file looked like, to find out later whether somebody has changed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub length: u64,
    /// When its content last changed, if the system knows.
    pub modified: Option<SystemTime>,
    /// The end of its content. That of a project lists its entries with their checksums.
    pub end: Vec<u8>,
}

impl Seen {
    /// The most bytes of a file's end that are kept.
    const END_BYTES: u64 = 1 << 16;

    /// The file at `path` now. `None` if there is nothing. Anything but a file counts as an empty one.
    pub fn at(path: &Path) -> std::io::Result<Option<Self>> {
        let found = match std::fs::metadata(path) {
            Ok(found) => found,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut seen = Self {
            length: 0,
            modified: found.modified().ok(),
            end: Vec::new(),
        };
        // Checked before opening, which would wait forever on a named pipe.
        if found.is_file() {
            let mut file = match File::open(path) {
                Ok(file) => file,
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error),
            };
            seen.length = found.len();
            file.seek(SeekFrom::Start(found.len().saturating_sub(Self::END_BYTES)))?;
            file.take(Self::END_BYTES).read_to_end(&mut seen.end)?;
        }
        Ok(Some(seen))
    }
}

/// Writes only what differs from the content that a file has, from its start on.
pub struct Differences<'a> {
    /// Without a disk, nothing is written, and the first difference is an error.
    disk: Option<&'a dyn Disk>,
    /// Always stands at `at`.
    file: &'a mut File,
    at: u64,
    old: Vec<u8>,
}

impl<'a> Differences<'a> {
    /// Gives the file the content that is written to this.
    pub fn replace(disk: &'a dyn Disk, file: &'a mut File) -> std::io::Result<Self> {
        Self::new(Some(disk), file)
    }

    /// Checks that the file has the content that is written to this.
    pub fn find(file: &'a mut File) -> std::io::Result<Self> {
        Self::new(None, file)
    }

    fn new(disk: Option<&'a dyn Disk>, file: &'a mut File) -> std::io::Result<Self> {
        file.rewind()?;
        Ok(Self {
            disk,
            file,
            at: 0,
            old: Vec::new(),
        })
    }

    /// Ends the file here.
    pub fn finish(self) -> std::io::Result<()> {
        if self.file.metadata()?.len() == self.at {
            return Ok(());
        }
        match self.disk {
            Some(_) => self.file.set_len(self.at),
            None => Err(ErrorKind::InvalidData.into()),
        }
    }
}

impl Write for Differences<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.old.clear();
        let length = bytes.len() as u64;
        Read::take(&mut *self.file, length).read_to_end(&mut self.old)?;
        if self.old != bytes {
            let disk = self.disk.ok_or(ErrorKind::InvalidData)?;
            self.file.seek(SeekFrom::Start(self.at))?;
            disk.write(self.file, bytes)?;
        }
        self.at += length;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
