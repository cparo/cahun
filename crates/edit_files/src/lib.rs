//! Reads and writes the files that hold edits: presets, to apply to other photographs, and projects,
//! which hold one photograph with its edits. Also Cahun's settings file, which says which preset was used last.
//!
//! It reads presets with [`read_preset`] and [`check_preset`], and saves them with [`write_preset`]. It reads projects with
//! [`read_project`].
//! [`SavedProject`] is a project whose file can be saved again and again. Modules:
//!
//! - `preset`: what a preset may hold, and reading it.
//! - `preset_saving`: saving a preset, and whether the file that it replaces has comments.
//! - `presets_folder`: which presets the presets folder holds, and where a preset is.
//! - `settings`: the settings file.
//! - `compose`: reading and writing the settings of a compose edit.
//! - `curve`: reading the settings of a tone curve.
//! - `known`: which edits and versions this Cahun has, and which were removed.
//! - `state`: writing the settings and edits that a project or a preset keeps.
//! - `project`: a whole project, entry by entry.
//! - `snapshot`: the snapshots in a project.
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
mod compose;
mod curve;
mod description;
mod disk;
mod error;
mod known;
mod metadata;
mod preset;
mod preset_saving;
mod presets_folder;
mod project;
mod saved_project;
mod settings;
mod snapshot;
mod state;
mod table;
mod text;

pub use disk::Existing;
pub use error::{Mistake, PresetError, PresetSaveError, ProjectError, SaveError, SettingsError};
pub use preset::{CheckedPreset, CheckedState, Preset, UpdatedState, check_preset, read_preset};
pub use preset_saving::{Comments, find_comments, write_preset};
pub use presets_folder::{PresetList, PresetPlace, list_presets};
pub use project::{Faults, Project, read_project, write_project};
pub use saved_project::SavedProject;
pub use settings::{Settings, read_settings, write_settings};
pub use snapshot::{is_kept, read_snapshot};
