//! Cahun's settings file, which holds only the last preset used.
//!
//! It is a TOML file with one line, such as `last_preset = "Soft.toml"`. An empty file means that no preset was used.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use toml::de::DeTable;

use crate::disk::{Disk, SystemDisk, Temporary};
use crate::error::SettingsError;
use crate::preset::add_toml_errors;
use crate::presets_folder::PresetPlace;
use crate::table::{Mistakes, Table};
use crate::text::string;

/// The largest settings file that is read. No system has paths that come close.
const MAX_FILE_BYTES: u64 = 1 << 16;

/// The name of the only setting.
const LAST_PRESET: &str = "last_preset";

/// What Cahun remembers from one time to the next.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    /// The preset that was used last. `None` if that was none.
    pub last_preset: Option<PresetPlace>,
}

/// Reads the settings at `path`. Without a file, they are the defaults.
///
/// # Errors
///
/// When there is something that cannot be read, or that is damaged.
pub fn read_settings(path: &Path) -> Result<Settings, SettingsError> {
    let found = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Settings::default());
        }
        Err(error) => return Err(SettingsError::Read(error)),
    };
    // Checked before opening, which would wait forever on a named pipe.
    if !found.is_file() {
        return Err(SettingsError::NotAFile);
    }
    let mut contents = Vec::new();
    File::open(path)
        .map_err(SettingsError::Read)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut contents)
        .map_err(SettingsError::Read)?;
    parse(&contents)
}

/// Writes the settings at `path`, in place of any file there, which stays until the new one is complete. Creates the
/// folder if there is none.
///
/// # Errors
///
/// When they cannot be written. What was there is then as it was.
pub fn write_settings(path: &Path, settings: &Settings) -> Result<(), SettingsError> {
    let text = match &settings.last_preset {
        None => String::new(),
        Some(place) => {
            let words = place.as_path().to_str().ok_or(SettingsError::NotText)?;
            format!("{LAST_PRESET} = {}\n", string(words))
        }
    };
    replace(&SystemDisk, path, text.as_bytes()).map_err(SettingsError::Write)
}

/// Gives the file at `path` this content, through another file that takes its place once it is complete.
fn replace(disk: &dyn Disk, path: &Path, content: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(folder)?;
    let new = Temporary::new(folder)?;
    let mut file = disk.create(new.path())?;
    disk.write(&mut file, content)?;
    disk.flush(&file)?;
    drop(file);
    new.rename(disk, path)
}

/// Reads settings with these contents.
fn parse(contents: &[u8]) -> Result<Settings, SettingsError> {
    if contents.len() as u64 > MAX_FILE_BYTES {
        return Err(SettingsError::TooLarge);
    }
    let mut mistakes = Mistakes::new(contents);
    let mut settings = Settings::default();
    match std::str::from_utf8(contents) {
        Err(error) => {
            let problem = "this is not text in UTF-8, which it must be";
            mistakes.add(error.valid_up_to(), problem.to_owned());
        }
        Ok(text) => {
            let (file, errors) = DeTable::parse_recoverable(text);
            if errors.is_empty() {
                let mut table = Table::new(file.get_ref(), 0..0, "");
                settings.last_preset = read_last_preset(&mut table, &mut mistakes);
                table.finish(&mut mistakes);
            } else {
                add_toml_errors(&mut mistakes, &errors);
            }
        }
    }
    if mistakes.count() > 0 {
        return Err(SettingsError::Mistakes(mistakes.into_sorted()));
    }
    Ok(settings)
}

fn read_last_preset(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Option<PresetPlace> {
    let value = table.get(LAST_PRESET)?;
    let place = value.get_ref().as_str().and_then(PresetPlace::from_text);
    if place.is_none() {
        let allowed = "the name of a file in the presets folder or the full path of another";
        table.add_wrong(mistakes, LAST_PRESET, value, allowed);
    }
    place
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::path::PathBuf;

    use test_files::folder::TemporaryFolder;

    use super::*;

    /// A full path on this system.
    fn full() -> PathBuf {
        std::env::temp_dir().join("my \"looks\" \\ ä\n.txt")
    }

    #[test]
    fn test_write_settings_holds_one_name_or_path_and_nothing_else() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        // Its folder is created too.
        let path = folder.path().join("Cahun").join("settings.toml");
        assert_eq!(read_settings(&path)?, Settings::default());
        let elsewhere = full();
        for (last_preset, expected) in [
            (
                Some(PresetPlace::InFolder("Soft light.toml".into())),
                "last_preset = \"Soft light.toml\"\n".to_owned(),
            ),
            (
                Some(PresetPlace::Elsewhere(elsewhere.clone())),
                format!(
                    "last_preset = {}\n",
                    string(elsewhere.to_str().ok_or("no text")?)
                ),
            ),
            (None, String::new()),
        ] {
            let settings = Settings { last_preset };
            write_settings(&path, &settings)?;
            assert_eq!(std::fs::read_to_string(&path)?, expected);
            assert_eq!(read_settings(&path)?, settings);
            // Nothing else is left behind.
            assert_eq!(std::fs::read_dir(folder.path().join("Cahun"))?.count(), 1);
        }
        Ok(())
    }

    #[test]
    fn test_read_settings_refuses_what_is_damaged_and_saving_replaces_it()
    -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("settings.toml");
        let large = format!("#{}", "x".repeat(MAX_FILE_BYTES as usize));
        for damaged in [
            &b"last_preset = "[..],
            b"last_preset = 3",
            b"last_preset = \"\"",
            b"last_preset = \"..\"",
            b"last_preset = \"../Soft.toml\"",
            b"last_preset = \"looks/Soft.toml\"",
            b"last_preset = \"Soft.toml/\"",
            b"last_preset = \"Soft.toml\"\nlast_photo = \"a.raf\"",
            b"\xff\xfe",
            b"\0\0\0\0",
            large.as_bytes(),
        ] {
            std::fs::write(&path, damaged)?;
            let shown = String::from_utf8_lossy(&damaged[..damaged.len().min(40)]);
            assert!(read_settings(&path).is_err(), "{shown}");
            write_settings(&path, &Settings::default())?;
            assert_eq!(read_settings(&path)?, Settings::default());
        }
        Ok(())
    }

    #[test]
    fn test_parse_survives_any_damage() {
        let whole = b"last_preset = \"Soft.toml\" # \\u00e4\n";
        assert!(parse(whole).is_ok());
        for length in 0..whole.len() {
            let _ = parse(&whole[..length]);
            for byte in [0, b'[', b'"', b'=', b'\\', b'/', 0xff] {
                let mut damaged = whole.to_vec();
                damaged[length] = byte;
                let _ = parse(&damaged);
            }
        }
    }

    #[test]
    fn test_read_settings_refuses_a_folder() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let result = read_settings(folder.path());
        assert!(matches!(result, Err(SettingsError::NotAFile)), "{result:?}");
        let result = write_settings(folder.path(), &Settings::default());
        assert!(matches!(result, Err(SettingsError::Write(_))), "{result:?}");
        assert!(folder.path().is_dir());
        Ok(())
    }

    /// A disk that is full.
    #[derive(Debug)]
    struct FullDisk;

    impl Disk for FullDisk {
        fn write(&self, _file: &mut File, _bytes: &[u8]) -> std::io::Result<()> {
            Err(std::io::ErrorKind::StorageFull.into())
        }
    }

    #[test]
    fn test_replace_leaves_the_old_file_when_it_fails() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let path = folder.path().join("settings.toml");
        std::fs::write(&path, "old")?;
        assert!(replace(&FullDisk, &path, b"new").is_err());
        assert_eq!(std::fs::read(&path)?, b"old");
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 1);
        Ok(())
    }
}
