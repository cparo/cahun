//! Connects the window to the system it runs on. The only module that names a platform crate.

use std::path::Path;

use editor_ui::{Requests, System};

/// Two numbers that tell the file that `path` leads to from every other, whatever its name.
///
/// # Errors
///
/// When there is no file, or the system does not let Cahun ask.
#[cfg(target_os = "macos")]
pub fn file_id(path: &Path) -> std::io::Result<(u64, u64)> {
    macos_platform::file_id(path)
}

/// The same where Cahun does not know how to ask the system: when the file was made, and its length. All names of a file
/// have these in common. Another file could too, such as an exact copy, and then Cahun only replaces less than it may.
#[cfg(not(target_os = "macos"))]
pub fn file_id(path: &Path) -> std::io::Result<(u64, u64)> {
    let found = std::fs::metadata(path)?;
    let time = found.created().or_else(|_| found.modified())?;
    let since = time
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    Ok((since.as_nanos() as u64, found.len()))
}

/// The system that this program was built for. Only macOS asks anything of the window so far.
pub struct Platform;

#[cfg(target_os = "macos")]
impl System for Platform {
    fn connect(&self, requests: Requests) {
        let files = requests.clone();
        macos_platform::connect(move |paths| files.open(paths), move || requests.quit());
    }

    fn answer_quit(&self, may_quit: bool) {
        macos_platform::answer_quit(may_quit);
    }
}

#[cfg(not(target_os = "macos"))]
impl System for Platform {
    fn connect(&self, _requests: Requests) {}

    fn answer_quit(&self, _may_quit: bool) {}
}
