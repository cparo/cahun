//! The edit settings of a photograph, and the processing that applies them: demosaicing, white
//! balance, exposure, tone curve, crop, sharpening, the hot pixel fix and noise reduction.
//!
//! This crate reads and writes no files, draws nothing on screen, and holds no platform-specific
//! code. [`develop::develop`] turns sensor values into a first color image, and
//! [`edit::EditChain::apply`] applies edits to it. Its picture is what [`frame::Framed::cut`] leaves. Modules:
//!
//! - [`metadata`]: the types that describe a photo's metadata.
//! - [`sensor`]: sensor values, and what is needed to use them.
//! - [`develop`]: the steps from sensor values to a color image.
//! - [`edit`]: the edit chain, and every kind of edit in it.
//! - [`hot_pixels`]: the hot pixel fix of the sensor stage.
//! - [`noise_reduction`]: the noise reduction step of the sensor stage.
//! - `noise`: how strong a photo's noise is.
//! - [`white_balance`]: the light that the sensor stage makes neutral.
//! - `neutral`: the picker, which finds the light that makes a place neutral.
//! - [`exposure`]: the exposure edit.
//! - [`tone_curve`]: the tone curve edit.
//! - [`sharpening`]: the sharpening edit.
//! - [`compose`]: the compose edit, which turns the picture and sets the frame.
//! - `fitting`: where the frame then lies, so that it stays inside the photo.
//! - [`placing`]: what a compose edit becomes when the user drags its frame, turns it or chooses a ratio.
//! - [`turning`]: turning an image, and where each part of the photo then lies.
//! - [`frame`]: the frame that an image in the edit chain carries.
//! - `route`: which pixels each edit of a chain needs from the one before.
//! - [`histogram`]: how much of an image has each lightness, to show behind a tone curve.
//! - `near_black`: how much of a change in lightness colors follow close to black.
//! - `starting_curve`: the tone curves that photos open with.
//! - `bezier`: the segments that a tone curve is made of.
//! - [`reduce`]: making an image smaller, to show it.
//! - [`preview`]: the images kept for an open photo, and quick previews made from them.
//! - [`export`]: the export settings.
//! - [`state`]: everything about a photo that the user can change.
//! - [`snapshot`]: the snapshots of a project.
//! - [`printable`]: text from files, made safe to show.
//! - [`setting`]: what a setting may be.
//! - `demosaic`: the sensor values to demosaic, and averaging them to find the colors not recorded.
//! - `markesteijn`: Markesteijn's algorithm, which finds them for X-Trans sensors.
//! - `x_trans`: the pattern of those sensors, and the pixels the algorithm mixes at each place in it.
//! - `homogeneity`: choosing between the algorithm's versions of an image by how smooth they are.
//! - [`workers`]: sharing work out over the processor's cores, and giving it up.
//! - [`image`]: color images, whose type states their color space.
//! - [`part`]: a rectangle of an image's pixels.
//! - [`color`]: color spaces and the conversions between them.
//! - `error`: why sensor values, edit settings or a picked place can be unusable, and that work was abandoned.

#![forbid(unsafe_code)]

mod bezier;
pub mod color;
pub mod compose;
mod demosaic;
pub mod develop;
pub mod edit;
mod error;
pub mod export;
pub mod exposure;
mod fitting;
pub mod frame;
pub mod histogram;
mod homogeneity;
pub mod hot_pixels;
pub mod image;
mod markesteijn;
pub mod metadata;
mod near_black;
mod neutral;
mod noise;
pub mod noise_reduction;
pub mod part;
pub mod placing;
pub mod preview;
pub mod printable;
pub mod reduce;
mod route;
pub mod sensor;
pub mod setting;
pub mod sharpening;
pub mod snapshot;
mod starting_curve;
pub mod state;
pub mod tone_curve;
pub mod turning;
pub mod white_balance;
pub mod workers;
mod x_trans;

pub use error::{Abandoned, CurveError, EditError, PickError, SensorError};
