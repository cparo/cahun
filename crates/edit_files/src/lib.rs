//! Reads and writes the files that hold edits: presets, to apply to other photographs, and projects,
//! which hold one photograph with its edits. Also Cahun's settings file, which says which preset was used last.
//!
//! So far it reads presets, with [`read_preset`] and [`check_preset`], and projects, with [`read_project`].
//! [`SavedProject`] is a project whose file can be saved again and again. Modules:
//!
//! - `preset`: what a preset may hold, and reading it.
//! - `presets_folder`: which presets the presets folder holds, and where a preset is.
//! - `settings`: the settings file.
//! - `curve`: reading the settings of a tone curve.
//! - `state`: writing the settings and edits that a project keeps.
//! - `project`: a whole project, entry by entry.
//! - `saved_project`: a project on a disk, and saving it without ever risking it.
//! - `disk`: what saving does to files, one operation at a time.
//! - `archive`: the ZIP archive that a project is, and every check of its structure.
//! - `description`: what is needed to use the sensor values.
//! - `metadata`: the metadata of a photo.
//! - `table`: reading the settings in one table of a TOML file, and noting every mistake.
//! - `text`: numbers and text as TOML writes them.
//! - `error`: why a file cannot be used.

#![forbid(unsafe_code)]

mod archive;
mod curve;
mod description;
mod disk;
mod error;
mod metadata;
mod preset;
mod presets_folder;
mod project;
mod saved_project;
mod settings;
mod state;
mod table;
mod text;

pub use error::{Mistake, PresetError, ProjectError, SaveError, SettingsError};
pub use preset::{CheckedPreset, Preset, check_preset, read_preset};
pub use presets_folder::{PresetList, PresetPlace, list_presets};
pub use project::{Project, Snapshot, read_project, write_project};
pub use saved_project::SavedProject;
pub use settings::{Settings, read_settings, write_settings};
