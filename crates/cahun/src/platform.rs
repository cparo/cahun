//! Connects the window to the system it runs on. The only module that names a platform crate.

use editor_ui::{Requests, System};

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
