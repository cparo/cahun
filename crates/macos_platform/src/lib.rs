//! What Cahun needs from macOS that its window toolkit does not offer: a say in when it quits. macOS ends a
//! program on Cmd+Q, on Quit in the Dock's menu and on logging out. With [`on_quit`], Cahun is asked first, and
//! [`agree_to_quit`] is its answer. On other systems this crate is empty. Modules:
//!
//! - `delegate`: the only `unsafe` code, which talks to macOS.

#![cfg(target_os = "macos")]
#![deny(unsafe_code)]

mod delegate;

pub use delegate::{agree_to_quit, on_quit};
