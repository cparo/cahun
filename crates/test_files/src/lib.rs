//! Made-up files for the tests of the other crates. Only tests use this crate. Modules:
//!
//! - [`raw`]: small raw files, so that no real photo is needed.
//! - [`project`]: changes in the text of a project, as if made by hand.
//! - [`folder`]: a folder for the files of one test, and links in it.

#![forbid(unsafe_code)]

pub mod folder;
pub mod project;
pub mod raw;
