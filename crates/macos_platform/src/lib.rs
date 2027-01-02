//! What Cahun needs from macOS that its window toolkit does not offer. [`connect`] sets up both:
//!
//! - The files that the Finder asks Cahun to open. macOS sends them only to a program in an application bundle.
//! - A say in when Cahun quits. macOS ends a program on Cmd+Q, on Quit in the Dock's menu and on logging out. It
//!   asks Cahun first, and [`agree_to_quit`] is the answer.
//!
//! On other systems this crate is empty. Modules:
//!
//! - `delegate`: the only `unsafe` code, which talks to macOS.

#![cfg(target_os = "macos")]
#![deny(unsafe_code)]

mod delegate;

pub use delegate::{agree_to_quit, connect};
