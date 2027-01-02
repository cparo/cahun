//! Cahun's window, drawn with iced. [`run`] shows it. It reaches files and the system's dialogs only through
//! [`Files`], and the system itself through [`System`], which the program around it supplies. Modules:
//!
//! - `app`: connects the window's state to iced.
//! - `state`: what the window shows, and how it changes.
//! - `editing`: the open project's edits, and when to save them.
//! - `previews`: which preview to calculate next, and which to show.
//! - `view`: what it looks like.
//! - `work`: what takes too long for the window's thread.
//! - `rendering`: calculating the previews.
//! - `preview_times`: measuring how soon the previews follow each control.
//! - `photo_view`: draws the photo with the graphics processor.
//! - `picture`: the photo as the graphics processor gets it.
//! - `files`: what the window needs to reach files.
//! - `system`: what the operating system asks of the window.
//! - `error`: why the window could not be shown.

#![forbid(unsafe_code)]

mod app;
mod editing;
mod error;
mod files;
mod photo_view;
mod picture;
mod preview_times;
mod previews;
mod rendering;
mod state;
mod system;
mod view;
mod work;

pub use app::run;
pub use error::{MeasureError, WindowError};
pub use files::{Choice, Files, Opened, Project, RawPhoto, SaveError, Source, StartError};
pub use preview_times::{PreviewTimes, time_previews};
pub use system::{Request, Requests, System};
