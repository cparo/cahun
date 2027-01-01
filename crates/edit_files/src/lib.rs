//! Reads and writes the files that hold edits: presets, to apply to other photographs, and projects,
//! which hold one photograph with its edits.
//!
//! So far it reads presets, with [`read_preset`]. Modules:
//!
//! - `preset`: what a preset may hold.
//! - `curve`: reading the settings of a tone curve.
//! - `table`: reading the settings in one table of a TOML file, and noting every mistake.
//! - `error`: why a file cannot be used.

#![forbid(unsafe_code)]

mod curve;
mod error;
mod preset;
mod table;

pub use error::{Mistake, PresetError};
pub use preset::{Preset, read_preset};
