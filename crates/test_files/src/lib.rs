//! Made-up files for the tests of the other crates. Only tests use this crate. Modules:
//!
//! - [`raw`]: small raw files, so that no real photo is needed.
//! - [`folder`]: a folder for the files of one test, and links in it.

#![forbid(unsafe_code)]

pub mod folder;
pub mod raw;
