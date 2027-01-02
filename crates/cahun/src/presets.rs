//! The presets and settings that the window uses, and where they are. What they hold is for `edit_files` to say.

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use edit_files::{Comments, Existing, PresetError, PresetPlace, Settings, SettingsError};
use editor_ui::{CheckedPreset, NewPreset, PresetFile, PresetList, PresetProblem, PresetSaveError};

use crate::replacing::{OpenFiles, seen, with_ending};
use crate::window::words;

/// How the name of a preset that Cahun saves ends.
pub const EXTENSION: &str = "toml";

/// The name that the save dialog offers first for a preset.
const SUGGESTED_NAME: &str = "New preset.toml";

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

    /// The place that the save dialog offers first for a preset made from the project at `project`: in the presets folder,
    /// which is created if there is none, or else beside the project.
    pub fn suggested_place(&self, project: &Path) -> PathBuf {
        // If it cannot be created, the user can still save the preset elsewhere.
        let folder = self.folder();
        let folder = folder.filter(|folder| std::fs::create_dir_all(folder).is_ok());
        folder.map_or_else(
            || project.with_file_name(SUGGESTED_NAME),
            |folder| folder.join(SUGGESTED_NAME),
        )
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

/// Saves this preset. `open` are the files that it must not replace.
///
/// # Errors
///
/// When it was not saved: because it would replace a file with comments and the user has not agreed to lose them, or
/// because anything went wrong. What was there is then as it was, and nothing is left behind.
pub fn save(open: &OpenFiles, preset: &NewPreset) -> Result<(), PresetSaveError> {
    let place = if is_toml(&preset.place.path) {
        preset.place.clone()
    } else {
        with_ending(&preset.place, EXTENSION)
    };
    let path = &place.path;
    if open.contain(path) {
        let problem = "it is a file of the photo that is open, which a preset never replaces";
        return Err(PresetSaveError::Failed(problem.to_owned()));
    }
    let is_right = || seen(path) == place.replaces && !open.contain(path);
    let existing = match place.replaces {
        Some(_) => Existing::ReplaceIf(&is_right),
        None => Existing::Keep,
    };
    // Any other file is not replaced, so its comments do not matter.
    if place.replaces.is_some() && !preset.may_lose_comments && is_right() {
        match edit_files::find_comments(path) {
            Comments::None => {}
            Comments::Some => return Err(PresetSaveError::LosesComments),
            Comments::Unknown => return Err(PresetSaveError::MayLoseComments),
        }
    }
    let layout = &preset.sensor.calibration().layout;
    let saved = edit_files::write_preset(path, &preset.state, layout, existing);
    saved.map_err(|error| PresetSaveError::Failed(words(error)))
}

/// Whether the name of this file ends in `.toml`, in capitals or not.
fn is_toml(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ending| ending.eq_ignore_ascii_case(EXTENSION))
}

/// The first of these mistakes in words, and how many more there are.
pub fn listed(mistakes: &[edit_files::Mistake]) -> Vec<String> {
    let first = mistakes.iter().take(MAX_MISTAKES).map(ToString::to_string);
    let more = mistakes.len().saturating_sub(MAX_MISTAKES);
    let more = (more > 0).then(|| format!("and {more} more"));
    first.chain(more).collect()
}

/// What to call the preset at `path`: its file's name without `.toml`.
fn preset_name(path: &Path) -> String {
    let name = if is_toml(path) {
        path.file_stem()
    } else {
        path.file_name()
    };
    printable(name.unwrap_or(path.as_os_str()))
}

/// A name on one line, with a sign in place of what cannot be shown.
fn printable(name: &OsStr) -> String {
    editor_core::printable::printable(&name.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::process::Command;

    use editor_core::compose::{ChosenRatio, Compose, Guide, Placed, Ratio};
    use editor_core::develop::WhiteBalanceSetting;
    use editor_core::edit::{Edit, EditKind, Need};
    use editor_core::export::ExportFormat;
    use editor_core::exposure::Exposure;
    use editor_core::frame::Framing;
    use editor_core::sharpening::Sharpening;
    use editor_core::state::State;
    use editor_core::white_balance::ChosenLight;
    use editor_ui::{ChosenPlace, Files, Opened, Project, Source};
    use std::sync::Arc;
    use test_files::folder::{TemporaryFolder, link};

    use super::*;
    use crate::arguments::ExportOptions;
    use crate::develop::{Note, develop};
    use crate::replacing::chosen;
    use crate::window::SystemFiles;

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

    /// A state with a skipped edit, and settings that change the image.
    fn edited() -> Result<State, Box<dyn Error>> {
        let mut state = State::starting(0.72);
        let light = ChosenLight::new(4100.3, 7.7)?;
        state.sensor_stage.white_balance = WhiteBalanceSetting::Light(light);
        let exposure =
            |stops| Exposure::new(1, stops).map(|one| Edit::new(EditKind::Exposure(one)));
        let skipped = Edit {
            enabled: false,
            ..exposure(3.0)?
        };
        let sharpening = Edit::new(EditKind::Sharpening(Sharpening::default()));
        state
            .chain
            .edits
            .extend([exposure(1.0 / 3.0)?, skipped, sharpening]);
        Ok(state)
    }

    /// A project, started from a made-up raw file in a folder of its own.
    struct Started {
        folder: TemporaryFolder,
        raw: PathBuf,
        project: Arc<dyn Project>,
        opened: Opened,
        state: State,
    }

    impl Started {
        fn new() -> Result<Self, Box<dyn Error>> {
            let folder = TemporaryFolder::new()?;
            let raw = folder.path().join("photo.raf");
            std::fs::write(&raw, test_files::raw::raf())?;
            let opened = SystemFiles::default().read_photo(&raw)?;
            let state = edited()?.suited_to(&Framing::of(&opened.sensor));
            let Source::Raw { raw: source, .. } = &opened.source else {
                return Err("not a raw file".into());
            };
            let project = source.start_project(&state, None);
            let project = project.map_err(|error| format!("{error:?}"))?;
            Ok(Self {
                folder,
                raw,
                project,
                opened,
                state,
            })
        }

        fn at(&self, name: &str) -> PathBuf {
            self.folder.path().join(name)
        }

        /// Saves a preset at this place.
        fn save_at(
            &self,
            place: ChosenPlace,
            may_lose_comments: bool,
        ) -> Result<(), PresetSaveError> {
            self.project.save_preset(&NewPreset {
                sensor: Arc::clone(&self.opened.sensor),
                state: self.state.clone(),
                place,
                may_lose_comments,
            })
        }

        /// Saves one at `path`, which the user has chosen just now.
        fn save(&self, path: &Path) -> Result<(), PresetSaveError> {
            self.save_at(chosen(path.to_owned()), false)
        }

        fn names(&self) -> std::io::Result<Vec<String>> {
            let entries = std::fs::read_dir(self.folder.path())?;
            let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
            let mut names = names.collect::<std::io::Result<Vec<_>>>()?;
            names.sort();
            Ok(names)
        }
    }

    fn failed<T>(problem: &str) -> Result<T, PresetSaveError> {
        Err(PresetSaveError::Failed(problem.to_owned()))
    }

    const OPEN: &str = "it is a file of the photo that is open, which a preset never replaces";
    const TAKEN: &str = "there is already a file with that name";
    const CHANGED: &str = "the file with that name has changed since it was chosen";

    #[test]
    fn test_saved_preset_gives_the_same_image_as_its_project() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        let preset = started.at("look.toml");
        assert_eq!(started.save(&preset), Ok(()));
        let options = ExportOptions {
            format: ExportFormat::Tiff,
            ..ExportOptions::default()
        };
        let image = |source: &Path, preset: Option<&Path>, name: &str| {
            let path = started.at(name);
            develop(source, preset, &path, &options)?;
            Ok::<_, Box<dyn Error>>(std::fs::read(path)?)
        };
        let from_project = image(&started.project.path(), None, "project.tif")?;
        let from_preset = image(&started.raw, Some(&preset), "preset.tif")?;
        assert!(from_project == from_preset);
        assert!(image(&started.raw, None, "plain.tif")? != from_preset);
        // The window reads it without a question, and has all but the skipped edit.
        let read = PresetFiles::default().read(&preset);
        let read = read.map_err(|error| format!("{error:?}"))?;
        assert!(read.mistakes.is_empty());
        let mut expected = started.state.chain.clone();
        expected.edits.retain(|edit| edit.enabled);
        assert!(expected.has_compose());
        assert_eq!(read.state.chain, expected);
        Ok(())
    }

    #[test]
    fn test_saved_ratio_waits_with_the_same_image_in_the_window_and_from_develop()
    -> Result<(), Box<dyn Error>> {
        let mut started = Started::new()?;
        let options = ExportOptions {
            format: ExportFormat::Tiff,
            ..ExportOptions::default()
        };
        let plain = started.at("plain.toml");
        assert_eq!(started.save(&plain), Ok(()));
        let ratio = ChosenRatio::new(1, 1).ok_or("no ratio")?;
        let placed = Placed::new([2.0, 1.0], [2.0, 2.0])?;
        let compose = Compose::new(1, Ratio::Of(ratio), Guide::Thirds)?;
        let compose = compose.with_angle(90.0)?.with_placed(Some(placed));
        for edit in &mut started.state.chain.edits {
            if edit.kind.sets_frame() {
                edit.kind = EditKind::Compose(compose);
            }
        }
        let preset = started.at("square.toml");
        assert_eq!(started.save(&preset), Ok(()));
        // What the window does with it for another photo: it starts a project, and exports that.
        let read = PresetFiles::default().read(&preset);
        let read = read.map_err(|error| format!("{error:?}"))?;
        let state = read.state.suited_to(&Framing::of(&started.opened.sensor));
        let Source::Raw { raw, .. } = &started.opened.source else {
            return Err("not a raw file".into());
        };
        let project = raw.start_project(&state, None);
        let project = project.map_err(|error| format!("{error:?}"))?;
        let image = |source: &Path, preset: Option<&Path>, name: &str| {
            let path = started.at(name);
            let notes = develop(source, preset, &path, &options)?;
            Ok::<_, Box<dyn Error>>((notes, std::fs::read(path)?))
        };
        let in_window = image(&project.path(), None, "window.tif")?;
        let from_preset = image(&started.raw, Some(&preset), "preset.tif")?;
        assert!(in_window == from_preset);
        // The frame is that of the camera, and the user is told which edit waits.
        let (notes, as_shot) = image(&started.raw, Some(&plain), "plain.tif")?;
        assert!(from_preset.1 == as_shot);
        assert!(!notes.iter().any(|note| matches!(note, Note::Waiting(..))));
        let need = Need::Frame(Ratio::Of(ratio));
        assert!(
            from_preset
                .0
                .contains(&Note::Waiting(state.chain.edits.len(), need))
        );
        Ok(())
    }

    #[test]
    fn test_save_asks_only_if_comments_are_lost() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        let path = started.at("look.toml");
        started.save(&path).map_err(|error| format!("{error:?}"))?;
        let new = std::fs::read(&path)?;
        // One that Cahun saved has no comments.
        assert_eq!(started.save(&path), Ok(()));
        for (old, expected) in [
            (SOFT, PresetSaveError::LosesComments),
            ("a = # mine", PresetSaveError::MayLoseComments),
        ] {
            std::fs::write(&path, old)?;
            let place = chosen(path.clone());
            assert_eq!(started.save_at(place.clone(), false), Err(expected));
            assert_eq!(std::fs::read(&path)?, old.as_bytes());
            assert_eq!(started.save_at(place.clone(), true), Ok(()));
            assert!(std::fs::read(&path)? == new);
            // The user agreed to lose those comments, and not any that came later.
            std::fs::write(&path, format!("{SOFT}# and more"))?;
            assert_eq!(started.save_at(place, true), failed(CHANGED));
        }
        std::fs::write(&path, "a = '# no'")?;
        assert_eq!(started.save(&path), Ok(()));
        assert_eq!(started.names()?, ["look.toml", "photo.cahun", "photo.raf"]);
        Ok(())
    }

    #[test]
    fn test_save_never_replaces_what_the_user_was_not_asked_about() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        let path = started.at("look.toml");
        // It appeared after the dialog had closed.
        let place = chosen(path.clone());
        std::fs::write(&path, SOFT)?;
        for may_lose in [false, true] {
            assert_eq!(started.save_at(place.clone(), may_lose), failed(TAKEN));
        }
        // It was replaced by another file since.
        let place = chosen(path.clone());
        std::fs::write(started.at("other"), SOFT)?;
        std::fs::rename(started.at("other"), &path)?;
        for may_lose in [false, true] {
            assert_eq!(started.save_at(place.clone(), may_lose), failed(CHANGED));
        }
        assert_eq!(std::fs::read(&path)?, SOFT.as_bytes());
        // If it has gone, there is nothing to replace.
        std::fs::remove_file(&path)?;
        assert_eq!(started.save_at(place, false), Ok(()));
        std::fs::create_dir(started.at("folder.toml"))?;
        assert_eq!(started.save(&started.at("folder.toml")), failed(TAKEN));
        Ok(())
    }

    #[test]
    fn test_save_adds_the_ending_only_to_a_name_that_is_free_with_it() -> Result<(), Box<dyn Error>>
    {
        let started = Started::new()?;
        for (name, real) in [("a", "a.toml"), ("b.txt", "b.txt.toml"), ("c.", "c..toml")] {
            // The user agreed to replace this one, but not that with the name that it gets.
            let (path, real) = (started.at(name), started.at(real));
            std::fs::write(&path, "mine")?;
            std::fs::write(&real, "mine too")?;
            assert_eq!(started.save(&path), failed(TAKEN), "{name}");
            assert_eq!(std::fs::read(&real)?, b"mine too");
            std::fs::remove_file(&real)?;
            assert_eq!(started.save(&path), Ok(()));
            assert!(real.is_file());
            assert_eq!(std::fs::read(&path)?, b"mine");
        }
        assert_eq!(started.save(&started.at("d.TOML")), Ok(()));
        assert!(started.names()?.contains(&"d.TOML".to_owned()));
        Ok(())
    }

    #[test]
    fn test_save_never_replaces_the_open_project_or_its_raw_file() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        let project = started.project.path();
        let before = [&started.raw, &project].map(std::fs::read);
        for (number, file) in [&started.raw, &project].into_iter().enumerate() {
            let hard = started.at(&format!("hard {number}.toml"));
            std::fs::hard_link(file, &hard)?;
            let soft = started.at(&format!("soft {number}.toml"));
            let is_link = link(file, &soft);
            for path in [Some(hard), is_link.then_some(soft)].iter().flatten() {
                for may_lose in [false, true] {
                    let result = started.save_at(chosen(path.clone()), may_lose);
                    assert_eq!(result, failed(OPEN), "{path:?}");
                }
            }
            // Under its own name, it is not a preset's file, and gets another name.
            assert_eq!(started.save(file), Ok(()));
        }
        // The raw file is known after it was moved too.
        let moved = started.at("moved.toml");
        std::fs::rename(&started.raw, &moved)?;
        assert_eq!(started.save(&moved), failed(OPEN));
        let after = [&moved, &project].map(std::fs::read);
        for (before, after) in before.into_iter().zip(after) {
            assert!(before? == after?);
        }
        Ok(())
    }

    #[test]
    fn test_save_replaces_a_link_and_not_its_target() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        let [target, soft] = ["target.toml", "link.toml"].map(|name| started.at(name));
        std::fs::write(&target, SOFT)?;
        if !link(&target, &soft) {
            eprintln!("skipped: no symbolic link could be made here");
            return Ok(());
        }
        // The target keeps its comments, so there is nothing to ask.
        assert_eq!(started.save(&soft), Ok(()));
        assert!(!std::fs::symlink_metadata(&soft)?.is_symlink());
        assert_eq!(std::fs::read(&target)?, SOFT.as_bytes());
        Ok(())
    }

    #[test]
    fn test_save_in_a_folder_that_is_not_there_says_why() -> Result<(), Box<dyn Error>> {
        let started = Started::new()?;
        match started.save(&started.at("missing").join("a.toml")) {
            Err(PresetSaveError::Failed(problem)) => {
                assert!(
                    problem.starts_with("the file could not be written: "),
                    "{problem}"
                );
            }
            other => return Err(format!("{other:?}").into()),
        }
        assert_eq!(started.names()?, ["photo.cahun", "photo.raf"]);
        Ok(())
    }

    #[test]
    fn test_suggested_place_is_in_the_presets_folder_if_there_can_be_one()
    -> Result<(), Box<dyn Error>> {
        let temporary = TemporaryFolder::new()?;
        let support = temporary.path().join("Cahun");
        let files = PresetFiles::new(Some(support.clone()));
        let project = Path::new("photos/a.cahun");
        let folder = files.folder().ok_or("no folder")?;
        assert!(!folder.exists());
        assert_eq!(files.suggested_place(project), folder.join(SUGGESTED_NAME));
        assert!(folder.is_dir());
        // The new preset is in the list.
        std::fs::write(files.suggested_place(project), SOFT)?;
        assert_eq!(files.list()?.files[0].name, "New preset");
        let beside = Path::new("photos").join(SUGGESTED_NAME);
        assert_eq!(PresetFiles::default().suggested_place(project), beside);
        std::fs::remove_dir_all(&support)?;
        std::fs::write(&support, "in the way")?;
        assert_eq!(files.suggested_place(project), beside);
        Ok(())
    }
}
