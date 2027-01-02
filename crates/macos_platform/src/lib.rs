//! What Cahun needs from macOS that its window toolkit does not offer. [`connect`] sets up the first two:
//!
//! - The files that the Finder asks Cahun to open. macOS sends them only to a program in an application bundle.
//! - A say in when Cahun quits. macOS ends a program on Cmd+Q, on Quit in the Dock's menu and on logging out. It
//!   asks Cahun first, and [`answer_quit`] is the answer.
//!
//! And [`file_id`] tells whether two names belong to one file.
//!
//! On other systems this crate is empty. Modules:
//!
//! - `delegate`: the only `unsafe` code, which talks to macOS.
//! - `file_id`: what macOS knows a file by.

#![cfg(target_os = "macos")]
#![deny(unsafe_code)]

mod delegate;
mod file_id;

pub use delegate::{answer_quit, connect};
pub use file_id::file_id;
