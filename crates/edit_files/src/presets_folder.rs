//! Which presets the presets folder holds, and where a preset is.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The most entries of the folder that are looked at.
const MAX_ENTRIES: usize = 10_000;

/// The most presets that are listed.
const MAX_PRESETS: usize = 1_000;

/// Where a preset is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetPlace {
    /// The file with this name in the presets folder.
    InFolder(PathBuf),
    /// The file with this full path, which is outside the presets folder.
    Elsewhere(PathBuf),
}

impl PresetPlace {
    /// Where the file at `path` is, if `folder` is the presets folder.
    pub fn new(path: &Path, folder: &Path) -> Self {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
        let is_folder = |parent: &Path| {
            // The same folder can have several paths, such as through a link.
            let real = |path: &Path| std::fs::canonicalize(path).ok();
            parent == folder || real(parent).is_some_and(|parent| Some(parent) == real(folder))
        };
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) if is_folder(parent) => Self::InFolder(name.into()),
            _ => Self::Elsewhere(path),
        }
    }

    /// The place that the settings file calls this. `None` if it is neither a file name nor a full path.
    pub(crate) fn from_text(text: &str) -> Option<Self> {
        let path = Path::new(text);
        if path.is_absolute() {
            return Some(Self::Elsewhere(path.to_owned()));
        }
        // Without this, "../a" or "a/b" could lead out of the folder.
        let is_name = path.file_name().is_some_and(|name| name == text);
        is_name.then(|| Self::InFolder(path.to_owned()))
    }

    /// What the settings file calls it.
    pub(crate) fn as_path(&self) -> &Path {
        match self {
            Self::InFolder(path) | Self::Elsewhere(path) => path,
        }
    }

    /// The path of the file, if `folder` is the presets folder.
    pub fn path(&self, folder: &Path) -> PathBuf {
        match self {
            Self::InFolder(name) => folder.join(name),
            Self::Elsewhere(path) => path.clone(),
        }
    }
}

/// What the presets folder holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PresetList {
    /// The names of the presets' files, in alphabetical order.
    pub names: Vec<OsString>,
    /// Whether some were left out, since there are too many files.
    pub is_cut: bool,
}

/// Lists the presets in the presets folder `folder`: the files whose names end in `.toml`, links to files included. Hidden
/// files are left out. No file is opened. A folder that does not exist holds none.
///
/// # Errors
///
/// When the system could not read the folder.
pub fn list_presets(folder: &Path) -> std::io::Result<PresetList> {
    list(folder, MAX_ENTRIES, MAX_PRESETS)
}

fn list(folder: &Path, max_entries: usize, max_presets: usize) -> std::io::Result<PresetList> {
    let mut entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PresetList::default());
        }
        Err(error) => return Err(error),
    };
    let mut names = Vec::new();
    for entry in entries.by_ref().take(max_entries) {
        let name = entry?.file_name();
        let path = folder.join(&name);
        let is_hidden = name.as_encoded_bytes().starts_with(b".");
        let extension = path.extension();
        let is_preset = extension.is_some_and(|ending| ending.eq_ignore_ascii_case("toml"));
        if !is_hidden && is_preset && path.is_file() {
            names.push(name);
        }
    }
    names.sort_by_cached_key(|name| (name.to_string_lossy().to_lowercase(), name.clone()));
    let is_cut = names.len() > max_presets || entries.next().is_some();
    names.truncate(max_presets);
    Ok(PresetList { names, is_cut })
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::process::Command;

    use test_files::folder::TemporaryFolder;

    use super::*;

    #[test]
    fn test_list_presets_lists_only_visible_toml_files_by_name() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let at = |name: &str| folder.path().join(name);
        for name in [
            "soft.toml",
            "Äußerst weich, für Regen.toml",
            "Bright.TOML",
            "notes.txt",
            ".hidden.toml",
            "._soft.toml",
            ".toml",
            "toml",
        ] {
            std::fs::write(at(name), "not even TOML")?;
        }
        std::fs::create_dir(at("folder.toml"))?;
        let _ = Command::new("ln")
            .arg("-s")
            .args([at("notes.txt"), at("link.toml")])
            .status();
        let _ = Command::new("ln")
            .arg("-s")
            .args([at("missing"), at("nowhere.toml")])
            .status();
        let _ = Command::new("mkfifo").arg(at("pipe.toml")).status();
        let mut expected = vec!["Bright.TOML", "soft.toml", "Äußerst weich, für Regen.toml"];
        if at("link.toml").exists() {
            expected.insert(1, "link.toml");
        }
        let found = list_presets(folder.path())?;
        // A disk can keep the same letters in another way, so only their number is compared for the last.
        assert_eq!(found.names.len(), expected.len(), "{found:?}");
        let last = expected.len() - 1;
        assert_eq!(found.names[..last], expected[..last]);
        assert!(!found.is_cut);
        Ok(())
    }

    #[test]
    fn test_list_stops_at_the_limits() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        for name in ["c.toml", "a.toml", "b.toml"] {
            std::fs::write(folder.path().join(name), "")?;
        }
        let all = list(folder.path(), 3, 3)?;
        assert!(!all.is_cut && all.names.len() == 3);
        let first = list(folder.path(), 3, 2)?;
        assert!(first.is_cut);
        assert_eq!(first.names, ["a.toml", "b.toml"]);
        let some = list(folder.path(), 2, 3)?;
        assert!(some.is_cut && some.names.len() == 2);
        Ok(())
    }

    #[test]
    fn test_list_presets_of_no_folder_is_empty() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let missing = folder.path().join("Presets");
        assert_eq!(list_presets(&missing)?, PresetList::default());
        assert!(!missing.exists());
        std::fs::write(&missing, "a file")?;
        assert!(list_presets(&missing).is_err());
        Ok(())
    }

    #[test]
    fn test_place_is_a_name_only_directly_in_the_folder() -> Result<(), Box<dyn Error>> {
        let temporary = TemporaryFolder::new()?;
        let folder = temporary.path().join("Presets");
        std::fs::create_dir(&folder)?;
        let inside = PresetPlace::InFolder("a.toml".into());
        assert_eq!(PresetPlace::new(&folder.join("a.toml"), &folder), inside);
        assert_eq!(inside.path(&folder), folder.join("a.toml"));
        // By another path to the same folder.
        let around = folder.join("..").join("Presets").join("a.toml");
        assert_eq!(PresetPlace::new(&around, &folder), inside);
        for outside in [
            temporary.path().join("a.toml"),
            folder.join("more").join("a.toml"),
        ] {
            let place = PresetPlace::new(&outside, &folder);
            assert_eq!(place, PresetPlace::Elsewhere(outside.clone()));
            assert_eq!(place.path(&folder), outside);
        }
        Ok(())
    }
}
