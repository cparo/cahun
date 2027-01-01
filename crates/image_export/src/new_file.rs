//! Files that appear under their name only once they are complete.

use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::error::ExportError;

/// A file with all its content, which still has a temporary name. It is deleted unless it is put in its
/// place.
#[derive(Debug)]
pub struct CompleteFile {
    temporary: PathBuf,
    destination: PathBuf,
}

impl CompleteFile {
    /// Creates a file in the folder of `destination`, with the content that `write` gives it. Whether there
    /// is a file at `destination` does not matter yet.
    pub fn write(
        destination: &Path,
        write: impl FnOnce(&mut BufWriter<File>) -> Result<(), ExportError>,
    ) -> Result<Self, ExportError> {
        let (temporary, file) = create_temporary(destination).map_err(ExportError::Write)?;
        // From here on, the file is deleted if anything fails.
        let complete = Self {
            temporary,
            destination: destination.to_owned(),
        };
        let mut out = BufWriter::new(file);
        write(&mut out)?;
        out.flush().map_err(ExportError::Write)?;
        // Some disks report only now that they had no room.
        out.get_ref().sync_all().map_err(ExportError::Write)?;
        Ok(complete)
    }

    /// Gives the file its name, unless there is already something with that name.
    pub fn put_in_free_place(self) -> Result<(), ExportError> {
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

    use test_files::folder::TemporaryFolder;

    use super::*;

    fn names(folder: &TemporaryFolder) -> std::io::Result<Vec<String>> {
        let entries = std::fs::read_dir(folder.path())?;
        let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
        names.collect()
    }

    fn write_text(out: &mut BufWriter<File>) -> Result<(), ExportError> {
        out.write_all(b"new").map_err(ExportError::Write)
    }

    #[test]
    fn test_put_in_free_place_leaves_only_the_file() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let file = CompleteFile::write(&path, write_text)?;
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
        let file = CompleteFile::write(&path, write_text)?;
        std::fs::write(&path, "old")?;
        let result = file.put_in_free_place();
        assert!(matches!(result, Err(ExportError::AlreadyExists)));
        assert_eq!(std::fs::read(&path)?, b"old");
        assert_eq!(names(&folder)?, ["photo.jpg"]);
        let result = CompleteFile::write(folder.path(), write_text)?.put_in_free_place();
        assert!(matches!(result, Err(ExportError::AlreadyExists)));
        Ok(())
    }

    #[test]
    fn test_write_leaves_nothing_after_a_failure() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let result = CompleteFile::write(&path, |out| {
            write_text(out)?;
            out.flush().map_err(ExportError::Write)?;
            Err(ExportError::Write(ErrorKind::StorageFull.into()))
        });
        assert!(matches!(result, Err(ExportError::Write(_))));
        assert!(names(&folder)?.is_empty());
        let missing = folder.path().join("missing").join("photo.jpg");
        let result = CompleteFile::write(&missing, write_text);
        assert!(matches!(result, Err(ExportError::Write(_))));
        Ok(())
    }

    #[test]
    fn test_write_passes_over_temporary_files_left_behind() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("photo.jpg");
        let one = CompleteFile::write(&path, write_text)?;
        let other = CompleteFile::write(&folder.path().join("other.jpg"), write_text)?;
        one.put_in_free_place()?;
        other.put_in_free_place()?;
        let mut names = names(&folder)?;
        names.sort();
        assert_eq!(names, ["other.jpg", "photo.jpg"]);
        Ok(())
    }
}
