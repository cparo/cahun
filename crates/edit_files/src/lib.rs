//! Reads and writes the files that hold edits: presets, to apply to other photographs, and projects,
//! which hold one photograph with its edits.
//!
//! So far it reads presets, with [`read_preset`], and reads and writes projects, with [`read_project`] and
//! [`write_project`]. Modules:
//!
//! - `preset`: what a preset may hold, and reading it.
//! - `curve`: reading the settings of a tone curve.
//! - `state`: the settings and edits that a project keeps, and writing them.
//! - `project`: a whole project, entry by entry.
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
mod error;
mod metadata;
mod preset;
mod project;
mod state;
mod table;
mod text;

pub use error::{Mistake, PresetError, ProjectError};
pub use preset::{Preset, read_preset};
pub use project::{Project, Snapshot, read_project, write_project};
pub use state::State;
