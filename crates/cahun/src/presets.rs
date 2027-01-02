//! The presets and settings that the window uses, and where they are. What they hold is for `edit_files` to say.

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use edit_files::{PresetError, PresetPlace, Settings, SettingsError};
use editor_ui::{CheckedPreset, PresetFile, PresetList, PresetProblem};

use crate::window::words;

/// The most mistakes that the window is given. It draws them all, even those that the user has to scroll to. `cahun
/// develop` lists every one.
const MAX_MISTAKES: usize = 200;

/// The presets folder and the settings file, and the presets that they name.
#[derive(Debug, Default)]
pub struct PresetFiles {
    /// The folder for Cahun's own files, unless the system has none.
    support: Option<PathBuf>,
}

impl PresetFiles {
    /// Those in this folder for Cahun's own files. Without one, no preset is listed and none is remembered.
    pub fn new(support: Option<PathBuf>) -> Self {
        Self { support }
    }

    /// The presets folder, which may not exist.
    pub fn folder(&self) -> Option<PathBuf> {
        Some(self.support.as_ref()?.join("Presets"))
    }

    fn settings(&self) -> Option<PathBuf> {
        Some(self.support.as_ref()?.join("settings.toml"))
    }

    /// The presets in the presets folder, or else why it cannot be read.
    pub fn list(&self) -> Result<PresetList, String> {
        let Some(folder) = self.folder() else {
            return Ok(PresetList::default());
        };
        let found = edit_files::list_presets(&folder).map_err(words)?;
        let files = found.names.iter().map(|name| {
            let path = folder.join(name);
            let name = preset_name(&path);
            PresetFile { path, name }
        });
        Ok(PresetList {
            files: files.collect(),
            is_cut: found.is_cut,
        })
    }

    /// Reads the preset at `path`, as `cahun develop --preset` does, and lists its mistakes.
    pub fn read(&self, path: &Path) -> Result<CheckedPreset, PresetProblem> {
        let unusable = |problem| Err(PresetProblem::Unusable(problem));
        let checked = match edit_files::check_preset(path) {
            Ok(checked) => checked,
            Err(PresetError::Read(error)) if error.kind() == ErrorKind::NotFound => {
                return Err(PresetProblem::Gone);
            }
            Err(PresetError::Mistakes(mistakes)) => {
                return unusable(format!("it has mistakes\n{}", listed(&mistakes).join("\n")));
            }
            Err(error) => return unusable(words(error)),
        };
        // The same preset has one path, whichever way it was chosen.
        let folder = self.folder().unwrap_or_default();
        let place = PresetPlace::new(path, &folder);
        let path = place.path(&folder);
        let mut name = preset_name(&path);
        if let (PresetPlace::Elsewhere(_), Some(parent)) = (&place, path.parent()) {
            let parent = parent.file_name().unwrap_or(parent.as_os_str());
            name.push_str(&format!(" (in {})", printable(parent)));
        }
        Ok(CheckedPreset {
            file: PresetFile { path, name },
            state: checked.preset.into(),
            mistakes: listed(&checked.mistakes),
        })
    }

    /// The preset in the settings file, or else why that cannot be read.
    pub fn last(&self) -> Result<Option<PathBuf>, String> {
        let (Some(folder), Some(settings)) = (self.folder(), self.settings()) else {
            return Ok(None);
        };
        let settings = edit_files::read_settings(&settings).map_err(|error| match error {
            SettingsError::Mistakes(mistakes) => listed(&mistakes).join("; "),
            error => words(error),
        })?;
        Ok(settings.last_preset.map(|place| place.path(&folder)))
    }

    /// Writes this preset to the settings file, or that none was used.
    pub fn remember(&self, preset: Option<&Path>) -> Result<(), String> {
        let (Some(folder), Some(path)) = (self.folder(), self.settings()) else {
            return Ok(());
        };
        let settings = Settings {
            last_preset: preset.map(|preset| PresetPlace::new(preset, &folder)),
        };
        edit_files::write_settings(&path, &settings).map_err(words)
    }

    /// Shows the presets folder with `show`, and creates it first if there is none.
    pub fn show_folder(&self, show: fn(&Path) -> std::io::Result<()>) -> Result<(), String> {
        let folder = self.folder();
        let folder = folder.ok_or("Cahun has no presets folder on this system yet")?;
        std::fs::create_dir_all(&folder).map_err(words)?;
        show(&folder).map_err(words)
    }
}

/// The first of these mistakes in words, and how many more there are.
fn listed(mistakes: &[edit_files::Mistake]) -> Vec<String> {
    let first = mistakes.iter().take(MAX_MISTAKES).map(ToString::to_string);
    let more = mistakes.len().saturating_sub(MAX_MISTAKES);
    let more = (more > 0).then(|| format!("and {more} more"));
    first.chain(more).collect()
}

/// What to call the preset at `path`: its file's name without `.toml`.
fn preset_name(path: &Path) -> String {
    let is_toml = (path.extension()).is_some_and(|ending| ending.eq_ignore_ascii_case("toml"));
    let name = if is_toml {
        path.file_stem()
    } else {
        path.file_name()
    };
    printable(name.unwrap_or(path.as_os_str()))
}

/// A name on one line, with a sign in place of what cannot be shown.
fn printable(name: &OsStr) -> String {
    let name = name.to_string_lossy();
    let shown = name.chars().map(|letter| {
        // Those that change the direction of the text could make a name look like another.
        let turns = matches!(letter, '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        if letter.is_control() || turns || matches!(letter, '\u{2028}' | '\u{2029}') {
            char::REPLACEMENT_CHARACTER
        } else {
            letter
        }
    });
    shown.collect()
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::process::Command;

    use editor_core::edit::EditKind;
    use test_files::folder::TemporaryFolder;

    use super::*;

    /// A folder for Cahun's own files with a presets folder in it, and that folder.
    fn with_folder() -> Result<(TemporaryFolder, PresetFiles, PathBuf), Box<dyn Error>> {
        let temporary = TemporaryFolder::new()?;
        let files = PresetFiles::new(Some(temporary.path().join("Cahun")));
        let folder = files.folder().ok_or("no folder")?;
        std::fs::create_dir_all(&folder)?;
        Ok((temporary, files, folder))
    }

    const SOFT: &str = "format_version = 1 # mine\n[[edit]]\ntype = \"exposure\"\nstops = 1\n";

    #[test]
    fn test_list_gives_names_without_their_ending() -> Result<(), Box<dyn Error>> {
        let (_temporary, files, folder) = with_folder()?;
        for name in ["soft.toml", "B.v2.TOML", "two lines \u{202e}lmot.toml"] {
            std::fs::write(folder.join(name), SOFT)?;
        }
        let list = files.list()?;
        let names: Vec<&str> = list.files.iter().map(|file| file.name.as_str()).collect();
        assert_eq!(names, ["B.v2", "soft", "two lines \u{fffd}lmot"]);
        assert_eq!(list.files[1].path, folder.join("soft.toml"));
        // Windows allows no file with such a name.
        assert_eq!(
            preset_name(Path::new("two\nlines.toml")),
            "two\u{fffd}lines"
        );
        // Without a place for them, there are none.
        assert_eq!(PresetFiles::default().list()?, PresetList::default());
        Ok(())
    }

    #[test]
    fn test_remember_keeps_a_name_or_a_full_path_and_nothing_else() -> Result<(), Box<dyn Error>> {
        let (temporary, files, folder) = with_folder()?;
        let settings = temporary.path().join("Cahun").join("settings.toml");
        assert_eq!(files.last()?, None);
        let inside = folder.join("soft.toml");
        let outside = temporary.path().join("look");
        let quoted = format!("{outside:?}");
        for (preset, expected) in [
            (Some(&inside), "last_preset = \"soft.toml\"\n".to_owned()),
            (Some(&outside), format!("last_preset = {quoted}\n")),
            (None, String::new()),
        ] {
            files.remember(preset.map(PathBuf::as_path))?;
            assert_eq!(std::fs::read_to_string(&settings)?, expected);
            assert_eq!(files.last()?.as_ref(), preset);
        }
        std::fs::write(&settings, "last_preset = 3")?;
        let problem = files.last().err().ok_or("read a damaged file")?;
        assert!(problem.starts_with("line 1: "), "{problem}");
        files.remember(None)?;
        assert_eq!(files.last()?, None);
        // Without a place for it, nothing is kept and nothing goes wrong.
        let nowhere = PresetFiles::default();
        nowhere.remember(Some(&inside))?;
        assert_eq!(nowhere.last()?, None);
        Ok(())
    }

    #[test]
    fn test_read_names_the_folder_of_a_preset_from_elsewhere() -> Result<(), Box<dyn Error>> {
        let (temporary, files, folder) = with_folder()?;
        let desk = temporary.path().join("desk");
        std::fs::create_dir(&desk)?;
        for (path, name) in [
            (folder.join("soft.toml"), "soft"),
            (desk.join("soft.toml"), "soft (in desk)"),
            (desk.join("any.txt"), "any.txt (in desk)"),
        ] {
            std::fs::write(&path, SOFT)?;
            let read = files.read(&path).map_err(|error| format!("{error:?}"))?;
            assert_eq!(
                (read.file.name.as_str(), &read.file.path),
                (name, &path),
                "{path:?}"
            );
            assert!(read.mistakes.is_empty());
            assert_eq!(std::fs::read(&path)?, SOFT.as_bytes());
        }
        // Chosen by another path, one in the folder is still the one in the list.
        let around = folder.join("..").join("Presets").join("soft.toml");
        let read = files.read(&around).map_err(|error| format!("{error:?}"))?;
        assert_eq!(read.file, files.list()?.files[0]);
        Ok(())
    }

    #[test]
    fn test_read_lists_mistakes_and_gives_the_rest() -> Result<(), Box<dyn Error>> {
        let (_temporary, files, folder) = with_folder()?;
        let path = folder.join("bad.toml");
        let contents = format!("{SOFT}[[edit]]\ntype = \"bloom\"\n[[edit]]\ntype = 3\n");
        std::fs::write(&path, &contents)?;
        let read = files.read(&path).map_err(|error| format!("{error:?}"))?;
        assert_eq!(read.mistakes.len(), 2);
        assert!(read.mistakes[0].starts_with("line 6: edit 2: "));
        assert!(matches!(
            read.state.chain.edits.as_slice(),
            [edit] if matches!(&edit.kind, EditKind::Exposure(exposure) if exposure.stops() == 1.0)
        ));
        assert_eq!(std::fs::read(&path)?, contents.as_bytes());
        // Of very many, the window gets only the first.
        let many: String = (0..5000).map(|n| format!("x{n} = 1\n")).collect();
        std::fs::write(&path, format!("format_version = 1\n{many}"))?;
        let read = files.read(&path).map_err(|error| format!("{error:?}"))?;
        assert_eq!(read.mistakes.len(), MAX_MISTAKES + 1);
        assert_eq!(
            read.mistakes.last().map(String::as_str),
            Some("and 4800 more")
        );
        Ok(())
    }

    #[test]
    fn test_read_says_why_a_preset_cannot_be_used_at_all() -> Result<(), Box<dyn Error>> {
        let (_temporary, files, folder) = with_folder()?;
        let path = folder.join("bad.toml");
        assert_eq!(files.read(&path), Err(PresetProblem::Gone));
        let edits = "[[edit]]\ntype = \"exposure\"\n".repeat(1001);
        for (contents, expected) in [
            (vec![b'#'; (1 << 20) + 1], "larger than 1 MiB"),
            (
                format!("format_version = 1\n{edits}").into(),
                "more than 1,000 edits",
            ),
            (b"format_version = 2".to_vec(), "from a newer Cahun"),
            (b"format_version = ".to_vec(), "line 1: not valid TOML"),
            (b"\xff".to_vec(), "line 1: this is not text in UTF-8"),
        ] {
            std::fs::write(&path, &contents)?;
            match files.read(&path) {
                Err(PresetProblem::Unusable(problem)) => {
                    assert!(problem.contains(expected), "{problem}");
                }
                other => return Err(format!("{expected}: {other:?}").into()),
            }
            assert!(std::fs::read(&path)? == contents);
        }
        // Neither a folder nor a pipe, which would never end, is opened.
        let _ = Command::new("mkfifo").arg(folder.join("pipe")).status();
        let mut others = vec![folder.clone()];
        others.extend(Some(folder.join("pipe")).filter(|pipe| pipe.exists()));
        for path in others {
            let expected = PresetProblem::Unusable("it is not a file".to_owned());
            assert_eq!(files.read(&path), Err(expected));
        }
        Ok(())
    }

    #[test]
    fn test_show_folder_creates_it_first() -> Result<(), Box<dyn Error>> {
        let temporary = TemporaryFolder::new()?;
        let files = PresetFiles::new(Some(temporary.path().join("Cahun")));
        let show = |folder: &Path| match folder.is_dir() && folder.ends_with("Cahun/Presets") {
            true => Ok(()),
            false => Err(ErrorKind::NotFound.into()),
        };
        files.show_folder(show)?;
        files.show_folder(show)?;
        assert!(files.show_folder(|_| Err(ErrorKind::Other.into())).is_err());
        let nowhere = PresetFiles::default().show_folder(|_| Ok(()));
        assert!(nowhere.is_err_and(|problem| problem.contains("no presets folder")));
        Ok(())
    }
}
