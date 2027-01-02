//! A folder for the files of one test.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// A new, empty folder that is deleted, with everything in it, when this value is dropped.
#[derive(Debug)]
pub struct TemporaryFolder(PathBuf);

impl TemporaryFolder {
    /// Creates a folder that no other test uses.
    ///
    /// # Errors
    ///
    /// When the system cannot create it.
    pub fn new() -> std::io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("cahun-test-{}-{count}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }

    /// Where the folder is.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        // A test cannot do anything about a folder that stays behind.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Makes a symbolic link at `at` that leads to `to`. Gives whether that worked: the standard library makes them in
/// another way on each system, and on Windows the program `ln` can make a copy instead.
pub fn link(to: &Path, at: &Path) -> bool {
    let _ = Command::new("ln").arg("-s").args([to, at]).status();
    std::fs::symlink_metadata(at).is_ok_and(|link| link.is_symlink())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_gives_folders_that_disappear() -> std::io::Result<()> {
        let (one, other) = (TemporaryFolder::new()?, TemporaryFolder::new()?);
        assert_ne!(one.path(), other.path());
        std::fs::write(one.path().join("file"), "text")?;
        let path = one.path().to_owned();
        drop(one);
        assert!(!path.exists() && other.path().exists());
        Ok(())
    }
}
