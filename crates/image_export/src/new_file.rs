//! Files that appear under their name only once they are complete.

use std::fs::File;
use std::io::{BufWriter, ErrorKind, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use editor_core::Abandoned;
use editor_core::workers::Workers;

use crate::error::ExportError;

/// A file with all its content, which still has a temporary name. It is deleted unless it is put in its
/// place.
#[derive(Debug)]
pub struct CompleteFile {
    temporary: PathBuf,
    destination: PathBuf,
    /// Say whether the work was abandoned.
    workers: Workers,
}

/// A file that takes nothing more once the work was abandoned.
#[derive(Debug)]
pub struct Unfinished<'a> {
    file: File,
    workers: &'a Workers,
}

impl Write for Unfinished<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if !self.workers.may_go_on() {
            return Err(std::io::Error::other(Abandoned));
        }
        // A large piece could keep a slow disk busy for long.
        self.file.write(&bytes[..bytes.len().min(MOST_AT_ONCE)])
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

impl Seek for Unfinished<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.file.seek(to)
    }
}

/// How many bytes are written before asking again whether the work was abandoned.
const MOST_AT_ONCE: usize = 1 << 20;

impl CompleteFile {
    /// Creates a file in the folder of `destination`, with the content that `write` gives it. Whether there
    /// is a file at `destination` does not matter yet.
    pub fn write(
        destination: &Path,
        workers: &Workers,
        write: impl FnOnce(&mut BufWriter<Unfinished<'_>>) -> Result<(), ExportError>,
    ) -> Result<Self, ExportError> {
        let (temporary, file) = create_temporary(destination).map_err(ExportError::Write)?;
        // From here on, the file is deleted if anything fails.
        let complete = Self {
            temporary,
            destination: destination.to_owned(),
            workers: workers.clone(),
        };
        let mut out = BufWriter::new(Unfinished { file, workers });
        let written = write(&mut out).and_then(|()| {
            out.flush().map_err(ExportError::Write)?;
            // Some disks report only now that they had no room.
            out.get_ref().file.sync_all().map_err(ExportError::Write)
        });
        // The reason for an error is then that the file took nothing more.
        complete.check_abandoned()?;
        written.map(|()| complete)
    }

    fn check_abandoned(&self) -> Result<(), Abandoned> {
        if self.workers.is_abandoned() {
            return Err(Abandoned);
        }
        Ok(())
    }

    /// Gives the file its name, in place of the file that has it, if `is_right` says so. If there is none any more,
    /// the name must still be free.
    pub fn replace_if(self, is_right: impl FnOnce() -> bool) -> Result<(), ExportError> {
        if std::fs::symlink_metadata(&self.destination).is_err() {
            return self.put_in_free_place();
        }
        if !is_right() {
            return Err(ExportError::Changed);
        }
        self.check_abandoned()?;
        std::fs::rename(&self.temporary, &self.destination).map_err(ExportError::Write)
    }

    /// Gives the file its name, unless there is already something with that name.
    pub fn put_in_free_place(self) -> Result<(), ExportError> {
        self.check_abandoned()?;
        // Renaming would replace a file. Creating an empty one first fails if there is anything there,
        // and keeps the name free from others.
        File::create_new(&self.destination).map_err(|error| {
            // For a folder with that name, Windows says only that access is denied.
            let taken = error.kind() == ErrorKind::AlreadyExists
                || std::fs::symlink_metadata(&self.destination).is_ok();
            if taken {
                ExportError::AlreadyExists
            } else {
                ExportError::Write(error)
            }
        })?;
        std::fs::rename(&self.temporary, &self.destination).map_err(|error| {
            // This call created the empty file. The error that matters is the first one.
            let _ = std::fs::remove_file(&self.destination);
            ExportError::Write(error)
        })
    }
}

impl Drop for CompleteFile {
    fn drop(&mut self) {
        // Once the file is in its place, there is nothing here to delete.
        let _ = std::fs::remove_file(&self.temporary);
    }
}

/// Creates a hidden file with an unused name in the folder of `destination`, since only a file on the same
/// disk can be renamed.
fn create_temporary(destination: &Path) -> std::io::Result<(PathBuf, File)> {
    let mut number: u32 = 0;
    loop {
        let name = format!(".cahun-export-{}-{number}.tmp", std::process::id());
        let path = destination.with_file_name(name);
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            // Another export's, or left behind when Cahun was stopped.
            Err(error) if error.kind() == ErrorKind::AlreadyExists && number < u32::MAX => {
                number += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::workers::AbandonSwitch;
    use test_files::folder::TemporaryFolder;

    use super::*;

    fn names(folder: &TemporaryFolder) -> std::io::Result<Vec<String>> {
        let entries = std::fs::read_dir(folder.path())?;
        let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
        names.collect()
    }

    fn write_text(out: &mut BufWriter<Unfinished<'_>>) -> Result<(), ExportError> {
        out.write_all(b"new").map_err(ExportError::Write)
    }

    #[test]
    fn test_put_in_free_place_leaves_only_the_file() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let file = CompleteFile::write(&path, &Workers::all(), write_text)?;
        assert!(!path.exists());
        file.put_in_free_place()?;
        assert_eq!(std::fs::read(&path)?, b"new");
        assert_eq!(names(&folder)?, ["photo.jpg"]);
        Ok(())
    }

    #[test]
    fn test_put_in_free_place_never_replaces_anything() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        // The other file can appear while this one is being written.
        let file = CompleteFile::write(&path, &Workers::all(), write_text)?;
        std::fs::write(&path, "old")?;
        let result = file.put_in_free_place();
        assert!(matches!(result, Err(ExportError::AlreadyExists)));
        assert_eq!(std::fs::read(&path)?, b"old");
        assert_eq!(names(&folder)?, ["photo.jpg"]);
        let result =
            CompleteFile::write(folder.path(), &Workers::all(), write_text)?.put_in_free_place();
        assert!(matches!(result, Err(ExportError::AlreadyExists)));
        Ok(())
    }

    #[test]
    fn test_write_leaves_nothing_after_a_failure() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let result = CompleteFile::write(&path, &Workers::all(), |out| {
            write_text(out)?;
            out.flush().map_err(ExportError::Write)?;
            Err(ExportError::Write(ErrorKind::StorageFull.into()))
        });
        assert!(matches!(result, Err(ExportError::Write(_))));
        assert!(names(&folder)?.is_empty());
        let missing = folder.path().join("missing").join("photo.jpg");
        let result = CompleteFile::write(&missing, &Workers::all(), write_text);
        assert!(matches!(result, Err(ExportError::Write(_))));
        Ok(())
    }

    #[test]
    fn test_write_stops_when_abandoned_in_the_middle() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let switch = AbandonSwitch::default();
        let workers = Workers::all().abandoned_by(&switch);
        let mut pieces = 0;
        let result = CompleteFile::write(&path, &workers, |out| {
            for _ in 0..1000 {
                out.write_all(&[7; 100_000]).map_err(ExportError::Write)?;
                pieces += 1;
                if pieces == 3 {
                    switch.abandon();
                }
            }
            Ok(())
        });
        assert!(matches!(result, Err(ExportError::Abandoned(_))));
        assert_eq!(pieces, 3);
        assert!(names(&folder)?.is_empty());
        Ok(())
    }

    #[test]
    fn test_abandoning_before_the_file_has_its_name_leaves_the_old_one()
    -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        for is_there in [false, true] {
            let switch = AbandonSwitch::default();
            let workers = Workers::all().abandoned_by(&switch);
            let file = CompleteFile::write(&path, &workers, write_text)?;
            // At the last moment.
            let result = file.replace_if(|| {
                switch.abandon();
                true
            });
            if is_there {
                assert!(matches!(result, Err(ExportError::Abandoned(_))));
                assert_eq!(std::fs::read(&path)?, b"old");
            } else {
                assert!(result.is_ok());
                std::fs::write(&path, "old")?;
            }
            let mut file = CompleteFile::write(&path, &Workers::all(), write_text)?;
            file.workers = workers;
            switch.abandon();
            assert!(matches!(
                file.put_in_free_place(),
                Err(ExportError::Abandoned(_))
            ));
            assert_eq!(names(&folder)?, ["photo.jpg"]);
        }
        Ok(())
    }

    #[test]
    fn test_replace_if_leaves_the_old_file_after_a_failure() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        // No disk gives a folder's name to a file.
        std::fs::create_dir(&path)?;
        std::fs::write(path.join("old"), "old")?;
        let file = CompleteFile::write(&path, &Workers::all(), write_text)?;
        let result = file.replace_if(|| true);
        assert!(matches!(result, Err(ExportError::Write(_))));
        assert_eq!(std::fs::read(path.join("old"))?, b"old");
        assert_eq!(names(&folder)?, ["photo.jpg"]);
        Ok(())
    }

    #[test]
    fn test_write_passes_over_temporary_files_left_behind() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let one = CompleteFile::write(&path, &Workers::all(), write_text)?;
        let other = CompleteFile::write(
            &folder.path().join("other.jpg"),
            &Workers::all(),
            write_text,
        )?;
        one.put_in_free_place()?;
        other.put_in_free_place()?;
        let mut names = names(&folder)?;
        names.sort();
        assert_eq!(names, ["other.jpg", "photo.jpg"]);
        Ok(())
    }
}
