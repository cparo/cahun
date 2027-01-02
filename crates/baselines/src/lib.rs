//! Compares what Cahun renders with approved baselines, so that a person is asked only about changes that
//! can matter. `docs/architecture/baselines.md` holds the rules. Modules:
//!
//! - [`case`]: what each baseline covers, and the run that compares them all.
//! - [`comparison`]: the difference between two outputs, and when it is flagged.
//! - `ms_ssim`: the measure behind that difference.
//! - [`output`]: rendered output, as kept in a baseline.
//! - [`review`]: shows a person the flagged changes.
//! - [`settle`]: writes down what the person decided on one.
//! - `scenes`: the made-up images that edits start from.
//! - `sensor_scenes`: the made-up sensor values that the sensor stage starts from.
//! - `store`: the format of baseline files.
//! - `error`: why a baseline could not be compared.
//!
//! Patent condition (ADR-0103): only tests and developer tools may use this crate, never what users run. So
//! its kind is "test support", which `cargo xtask check` keeps out of the program.

#![forbid(unsafe_code)]

pub mod case;
pub mod comparison;
mod error;
mod ms_ssim;
pub mod output;
pub mod review;
mod scenes;
mod sensor_scenes;
pub mod settle;
mod store;

pub use error::BaselineError;
