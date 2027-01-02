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

    fn agree_to_quit(&self) {
        macos_platform::agree_to_quit();
    }
}

#[cfg(not(target_os = "macos"))]
impl System for Platform {
    fn connect(&self, _requests: Requests) {}

    fn agree_to_quit(&self) {}
}
