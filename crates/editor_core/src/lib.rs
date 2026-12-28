//! The edit settings of a photograph, and the processing that applies them: demosaicing, white
//! balance, exposure, tone curve, crop, sharpening and noise reduction.
//!
//! This crate reads and writes no files, draws nothing on screen, and holds no platform-specific
//! code. So far it holds only [`metadata`], the types that describe a photo's metadata.

#![forbid(unsafe_code)]

pub mod metadata;
