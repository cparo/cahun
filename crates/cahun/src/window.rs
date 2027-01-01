//! Opening the window, with the files and dialogs that it needs.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use editor_core::sensor::SensorValues;
use editor_ui::{Choice, Files};
use rfd::AsyncFileDialog;

use crate::platform::Platform;

/// Shows the window until the user closes it, with the photo in the file `photo` if there is one.
pub fn open(photo: Option<PathBuf>) -> Result<()> {
    editor_ui::run(SystemFiles, Platform, photo).context("cannot open Cahun's window")
}

/// The system's files and dialogs.
struct SystemFiles;

impl Files for SystemFiles {
    fn choose_photo(&self) -> Choice {
        let dialog = AsyncFileDialog::new().add_filter("Raw files", &["raf", "RAF"]);
        let chosen = dialog.pick_file();
        Box::pin(async move { chosen.await.map(|file| file.path().to_owned()) })
    }

    fn read_photo(&self, path: &Path) -> Result<SensorValues, String> {
        if is_project(path) {
            return Err("Cahun cannot open projects yet".to_owned());
        }
        raw_import::read_sensor_values(path).map_err(|error| {
            // With its cause, such as what the system said.
            format!("{:#}", anyhow::Error::from(error))
        })
    }
}

/// Whether the file's name is that of a Cahun project.
fn is_project(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case("cahun"))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use super::*;

    /// Reads a file with this name and content for the window, and checks that the file does not change.
    fn read(name: &str, content: &[u8]) -> Result<Result<SensorValues, String>, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join(name);
        std::fs::write(&path, content)?;
        let result = SystemFiles.read_photo(&path);
        assert!(std::fs::read(&path)? == content, "{name} changed");
        Ok(result)
    }

    #[test]
    fn test_read_photo_reads_a_raw_file() -> Result<(), Box<dyn Error>> {
        let sensor = read("photo.raf", &test_files::raw::raf())??;
        assert_eq!(sensor.values()[1], test_files::raw::sensor_value(1));
        Ok(())
    }

    #[test]
    fn test_read_photo_says_what_is_wrong_with_truncated_files() -> Result<(), Box<dyn Error>> {
        let whole = test_files::raw::raf();
        for length in 0..whole.len() {
            let result = read("photo.raf", &whole[..length])?;
            let problem = result.err().ok_or(format!("{length} bytes were enough"))?;
            assert!(!problem.is_empty(), "{length}");
        }
        Ok(())
    }

    #[test]
    fn test_read_photo_never_panics_on_corrupted_files() -> Result<(), Box<dyn Error>> {
        let whole = test_files::raw::raf();
        let mut refused = 0;
        for at in 0..whole.len() {
            let mut corrupted = whole.clone();
            corrupted[at] = !corrupted[at];
            // Many a changed value still makes a photo, such as one of the sensor's.
            refused += usize::from(read("photo.raf", &corrupted)?.is_err());
        }
        assert!(refused > 0);
        Ok(())
    }

    #[test]
    fn test_read_photo_refuses_projects_and_missing_files() -> Result<(), Box<dyn Error>> {
        for name in ["photo.cahun", "PHOTO.CAHUN"] {
            let problem = read(name, b"anything")?.err();
            assert_eq!(problem.as_deref(), Some("Cahun cannot open projects yet"));
        }
        let problem = SystemFiles.read_photo(Path::new("no such file.raf")).err();
        let problem = problem.ok_or("read a missing file")?;
        // With what the system said about it.
        assert!(
            problem.starts_with("the file could not be read: "),
            "{problem}"
        );
        Ok(())
    }
}
