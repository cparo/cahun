//! Opening the window, with the files and dialogs that it needs.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use editor_core::sensor::SensorValues;
use editor_ui::{Choice, Files};
use rfd::AsyncFileDialog;

/// Shows the window until the user closes it, with the photo in the file `photo` if there is one.
pub fn open(photo: Option<PathBuf>) -> Result<()> {
    editor_ui::run(SystemFiles, photo).context("cannot open Cahun's window")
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
        raw_import::read_sensor_values(path).map_err(|error| {
            // With its cause, such as what the system said.
            format!("{:#}", anyhow::Error::from(error))
        })
    }
}
