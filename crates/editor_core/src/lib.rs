//! The edit settings of a photograph, and the processing that applies them: demosaicing, white
//! balance, exposure, tone curve, crop, sharpening and noise reduction.
//!
//! This crate reads and writes no files, draws nothing on screen, and holds no platform-specific
//! code. So far it turns sensor values into a first color image, with [`develop::develop`], without
//! any edit settings. Modules:
//!
//! - [`metadata`]: the types that describe a photo's metadata.
//! - [`sensor`]: sensor values, and what is needed to use them.
//! - [`develop`]: the steps from sensor values to a color image.
//! - `demosaic`: finding the two colors that each pixel did not record.
//! - [`image`]: color images, whose type states their color space.
//! - [`color`]: color spaces and the conversions between them.
//! - `error`: why sensor values can be unusable.

#![forbid(unsafe_code)]

pub mod color;
mod demosaic;
pub mod develop;
mod error;
pub mod image;
pub mod metadata;
pub mod sensor;

pub use error::SensorError;
