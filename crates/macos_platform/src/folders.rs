//! Where Cahun keeps its own files on macOS, and showing a folder in the Finder.

use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The system's program that opens files and folders, by its full path, so that no other can take its place.
const OPEN: &str = "/usr/bin/open";

/// What macOS knows the Finder by.
const FINDER: &str = "com.apple.finder";

/// The folder for Cahun's own files: `~/Library/Application Support/Cahun`. It may not exist yet. `None` if the user has
/// no home folder.
pub fn support_folder() -> Option<PathBuf> {
    support_folder_in(&std::env::home_dir()?)
}

fn support_folder_in(home: &Path) -> Option<PathBuf> {
    let folder = home
        .join("Library")
        .join("Application Support")
        .join("Cahun");
    home.is_absolute().then_some(folder)
}

/// Shows the folder at the full path `folder` in the Finder. This waits until the Finder was told, so it must not be called
/// on the window's thread.
///
/// # Errors
///
/// When it is not a folder with a full path, or macOS cannot show it.
pub fn show_folder(folder: &Path) -> std::io::Result<()> {
    // Anything else could be opened with another program, or taken for an option.
    if !folder.is_absolute() || !folder.is_dir() {
        return Err(ErrorKind::NotADirectory.into());
    }
    let status = finder_command(folder).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::other("the Finder did not open it"))
    }
}

/// What is run to show this folder. No shell is involved, so no name means anything special.
fn finder_command(folder: &Path) -> Command {
    let mut command = Command::new(OPEN);
    command.args(["-b", FINDER]).arg(folder);
    command.stdin(Stdio::null()).stdout(Stdio::null());
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_support_folder_is_in_the_home_folder() {
        let expected = Path::new("/Users/me/Library/Application Support/Cahun");
        let found = support_folder_in(Path::new("/Users/me"));
        assert_eq!(found.as_deref(), Some(expected));
        for home in ["", "me", "../me"] {
            assert_eq!(support_folder_in(Path::new(home)), None);
        }
    }

    #[test]
    fn test_finder_command_passes_any_folder_as_one_argument() {
        let folder = Path::new("/a b/$(touch x); \"c\" -a\n/Presets");
        let command = finder_command(folder);
        assert_eq!(command.get_program(), "/usr/bin/open");
        let arguments: Vec<_> = command.get_args().collect();
        assert_eq!(
            arguments,
            [
                "-b".as_ref(),
                "com.apple.finder".as_ref(),
                folder.as_os_str()
            ]
        );
        assert!(Path::new(OPEN).is_file());
    }

    #[test]
    fn test_show_folder_refuses_what_is_no_folder_with_a_full_path() {
        for path in ["/usr/bin/open", "/no such folder", ".", "-a", ""] {
            assert!(show_folder(Path::new(path)).is_err(), "{path}");
        }
    }
}
