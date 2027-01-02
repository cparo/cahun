//! What macOS knows a file by, whatever its name.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The numbers of the disk and of the file on it that `path` leads to, through links too. Two names of one file, such as
/// hard links or one in other letter case, give the same two numbers, and another file gives others.
///
/// # Errors
///
/// When there is no file, or macOS does not let Cahun ask.
pub fn file_id(path: &Path) -> std::io::Result<(u64, u64)> {
    let found = std::fs::metadata(path)?;
    Ok((found.dev(), found.ino()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_id_is_the_same_for_every_name_of_a_file() -> std::io::Result<()> {
        let folder = std::env::temp_dir().join(format!("cahun-file-id-{}", std::process::id()));
        std::fs::create_dir(&folder)?;
        let [file, hard, soft, copy] = ["a", "b", "c", "d"].map(|name| folder.join(name));
        let ids = || -> std::io::Result<[(u64, u64); 4]> {
            std::fs::write(&file, "content")?;
            std::fs::hard_link(&file, &hard)?;
            std::os::unix::fs::symlink(&file, &soft)?;
            std::fs::copy(&file, &copy)?;
            Ok([
                file_id(&file)?,
                file_id(&hard)?,
                file_id(&soft)?,
                file_id(&copy)?,
            ])
        };
        let ids = ids();
        let missing = file_id(&folder.join("missing"));
        std::fs::remove_dir_all(&folder)?;
        let [file, hard, soft, copy] = ids?;
        assert_eq!([hard, soft], [file; 2]);
        assert_ne!(copy, file);
        assert!(missing.is_err());
        Ok(())
    }
}
