//! Cahun's window, drawn with iced. [`run`] shows it. It reaches files and the system's dialogs only through
//! [`Files`], and the system itself through [`System`], which the program around it supplies. Modules:
//!
//! - `app`: connects the window's state to iced.
//! - `state`: what the window shows, and how it changes.
//! - `editing`: the open project's edits, what can be undone, and when to save them.
//! - `history`: what the user can undo and redo.
//! - `exporting`: the settings in the export panel, and the export that is running.
//! - `presets`: what the preset selector offers, and which preset was used last.
//! - `kinds`: what each kind of edit is called, and which can be added.
//! - `numbers`: the settings that are numbers, and how their sliders and fields show them.
//! - `strip`: where the steps are in the strip under the photo, and what the pointer does to them.
//! - `previews`: which preview to calculate next, and which to show.
//! - `zoom`: how large the photo is shown, and where it is in its area.
//! - `wipe`: where the line between two images is, and what a press on the photo takes hold of.
//! - `view`: what it looks like.
//! - `controls`: the controls of the selected step, beside the photo.
//! - `curve_changes`: what a tone curve becomes when a point or a handle of it changes.
//! - `curve_pointer`: what the pointer is on in the curve's grid, and what it does there.
//! - `curve_view`: draws the curve, its points and handles, and the histogram behind it.
//! - `shapes`: draws lines and knobs with the graphics processor.
//! - `fault_view`: what the questions about faulty presets, projects and snapshots look like.
//! - `strip_view`: what the strip looks like.
//! - `unseen`: a drawing of nothing, for widgets that only listen.
//! - `typing`: keeps shortcuts out of the fields that the user types in.
//! - `work`: what takes too long for the window's thread.
//! - `rendering`: calculating the previews.
//! - `preview_times`: measuring how soon the previews follow each control.
//! - `photo_view`: draws the photo with the graphics processor, and moves it with the pointer.
//! - `photo_texture`: sends the visible part of it there.
//! - `step_picture`: draws the strip's pictures with it.
//! - `picture`: the photo as the graphics processor gets it.
//! - `files`: what the window needs to reach files.
//! - `system`: what the operating system asks of the window.
//! - `error`: why the window could not be shown.

#![forbid(unsafe_code)]

mod app;
mod compose_controls;
mod compose_view;
mod controls;
mod curve_changes;
mod curve_pointer;
mod curve_view;
mod editing;
mod error;
mod exporting;
mod fault_view;
mod files;
mod history;
mod kinds;
mod numbers;
mod photo_texture;
mod photo_view;
mod picture;
mod presets;
mod preview_times;
mod previews;
mod rendering;
#[cfg(test)]
mod screen;
mod shapes;
mod snapshot_view;
mod state;
mod step_picture;
mod strip;
mod strip_view;
mod system;
mod typing;
mod unseen;
mod view;
mod wipe;
mod work;
mod zoom;

pub use app::run;
pub use error::{MeasureError, WindowError};
pub use files::{
    CheckedPreset, Choice, ChosenPlace, Export, Faults, Files, NewPreset, OpenPhoto, Opened,
    PlaceChoice, PresetFile, PresetList, PresetProblem, PresetSaveError, Project, ProjectFaults,
    RawPhoto, ReadSnapshot, SaveError, SeenFile, Source, StartError, UpdatedState, WantedSnapshot,
};
pub use preview_times::{PreviewTimes, time_previews};
pub use system::{Request, Requests, System};
pub use zoom::Level;
