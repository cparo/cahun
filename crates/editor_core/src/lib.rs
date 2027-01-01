//! The edit settings of a photograph, and the processing that applies them: demosaicing, white
//! balance, exposure, tone curve, crop, sharpening and noise reduction.
//!
//! This crate reads and writes no files, draws nothing on screen, and holds no platform-specific
//! code. [`develop::develop`] turns sensor values into a first color image, and
//! [`edit::EditChain::apply`] applies edits to it. Modules:
//!
//! - [`metadata`]: the types that describe a photo's metadata.
//! - [`sensor`]: sensor values, and what is needed to use them.
//! - [`develop`]: the steps from sensor values to a color image.
//! - [`edit`]: the edit chain, and every kind of edit in it.
//! - [`exposure`]: the exposure edit.
//! - [`tone_curve`]: the tone curve edit.
//! - `starting_curve`: the tone curves that photos open with.
//! - `bezier`: the segments that a tone curve is made of.
//! - [`export`]: the export settings.
//! - [`setting`]: what a setting may be.
//! - `demosaic`: finding the two colors that each pixel did not record.
//! - [`image`]: color images, whose type states their color space.
//! - [`color`]: color spaces and the conversions between them.
//! - `error`: why sensor values or edit settings can be unusable.

#![forbid(unsafe_code)]

mod bezier;
pub mod color;
mod demosaic;
pub mod develop;
pub mod edit;
mod error;
pub mod export;
pub mod exposure;
pub mod image;
pub mod metadata;
pub mod sensor;
pub mod setting;
mod starting_curve;
pub mod tone_curve;

pub use error::{CurveError, EditError, SensorError};
