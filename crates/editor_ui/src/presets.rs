//! What the preset selector offers, and which preset was used last. Like `state`, it does nothing itself.

use std::fmt;
use std::path::PathBuf;

use crate::files::{CheckedPreset, PresetFile, PresetList, PresetProblem};

/// The most characters of a preset's name that the selector shows, which fit beside the photo.
const MAX_NAME: usize = 32;

/// Something to choose in the preset selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetItem {
    /// No preset, which gives the starting chain.
    None,
    /// This preset.
    File(PresetFile),
    /// Any file, in the system's dialog.
    ChooseFile,
}

impl PresetItem {
    /// The item for this preset, or for none.
    pub fn of(preset: Option<&PresetFile>) -> Self {
        preset.map_or(Self::None, |file| Self::File(file.clone()))
    }
}

impl fmt::Display for PresetItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => f.write_str("None"),
            Self::File(file) => f.write_str(&shorten(&file.name)),
            Self::ChooseFile => f.write_str("Choose a file…"),
        }
    }
}

/// A name that fits in the selector. What is left out is in the middle, as similar names often differ at their ends.
fn shorten(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= MAX_NAME {
        return name.to_owned();
    }
    let end = MAX_NAME / 2;
    let start = MAX_NAME - end - 1;
    let (start, end) = (&letters[..start], &letters[letters.len() - end..]);
    start.iter().chain(&['…']).chain(end).collect()
}

/// What a raw file opens with.
#[derive(Debug, Clone)]
pub struct StartingPreset {
    /// The preset that was used last, or why that is not known.
    pub last: Result<Option<PathBuf>, String>,
    /// What reading it gave, if there is one.
    pub preset: Option<Result<CheckedPreset, PresetProblem>>,
}

/// What the window knows about presets, whichever photo is open.
#[derive(Debug, Default)]
pub struct Presets {
    list: PresetList,
    /// Why the presets folder could not be read.
    problem: Option<String>,
    /// What the selector offers.
    items: Vec<PresetItem>,
    /// Whether to read the presets folder again as soon as that is not going on.
    is_list_due: bool,
    is_listing: bool,
    /// The preset that was used last. Empty until that was read or one is used.
    last: Option<Option<PathBuf>>,
    /// Whether to keep that as soon as that is not going on.
    is_last_due: bool,
    is_remembering: bool,
}

impl Presets {
    /// The list may have changed.
    pub fn refresh(&mut self) {
        self.is_list_due = true;
    }

    /// Whether to read the presets folder now.
    pub fn next_listing(&mut self) -> bool {
        let is_due = self.is_list_due && !self.is_listing;
        if is_due {
            self.is_list_due = false;
            self.is_listing = true;
        }
        is_due
    }

    /// The presets folder was read, and the selector shows `chosen`.
    pub fn listed(&mut self, list: Result<PresetList, String>, chosen: Option<&PresetFile>) {
        self.is_listing = false;
        self.problem = list.as_ref().err().cloned();
        self.list = list.unwrap_or_default();
        self.offer(chosen);
    }

    /// Makes what the selector offers: none, those in the folder, any other that is chosen now, and a file.
    pub fn offer(&mut self, chosen: Option<&PresetFile>) {
        let other = chosen.filter(|file| !self.list.files.iter().any(|one| one.path == file.path));
        let files = self.list.files.iter().chain(other);
        let files = files.map(|file| PresetItem::File(file.clone()));
        let items = [PresetItem::None].into_iter().chain(files);
        self.items = items.chain([PresetItem::ChooseFile]).collect();
    }

    /// What the selector offers.
    pub fn items(&self) -> &[PresetItem] {
        &self.items
    }

    /// What to say about the list, if anything.
    pub fn note(&self) -> Option<String> {
        if let Some(problem) = &self.problem {
            return Some(format!("The presets folder cannot be read: {problem}."));
        }
        let words = "The presets folder holds too many files to list them all. Use “Choose a file…” for the others.";
        self.list.is_cut.then(|| words.to_owned())
    }

    /// The preset that was used last, if that is known already.
    pub fn last(&self) -> Option<&Option<PathBuf>> {
        self.last.as_ref()
    }

    /// The preset that was used last before the program was started.
    pub fn last_read(&mut self, last: Option<PathBuf>) {
        self.last.get_or_insert(last);
    }

    /// This preset, or none, was used just now.
    pub fn used(&mut self, preset: Option<PathBuf>) {
        self.last = Some(preset);
        self.is_last_due = true;
    }

    /// What to keep now as the last preset used.
    pub fn next_to_remember(&mut self) -> Option<Option<PathBuf>> {
        if !self.is_last_due || self.is_remembering {
            return None;
        }
        self.is_last_due = false;
        self.is_remembering = true;
        self.last.clone()
    }

    /// That was kept, or was not possible.
    pub fn remembered(&mut self) {
        self.is_remembering = false;
    }

    /// Whether anything is still to be kept.
    pub fn is_remembering(&self) -> bool {
        self.is_remembering || self.is_last_due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> PresetFile {
        PresetFile {
            path: format!("/presets/{name}.toml").into(),
            name: name.to_owned(),
        }
    }

    fn words(presets: &Presets) -> Vec<String> {
        presets.items().iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_listed_offers_none_every_preset_and_a_file() {
        let mut presets = Presets::default();
        let list = PresetList {
            files: vec![file("a"), file("b")],
            is_cut: false,
        };
        presets.listed(Ok(list.clone()), Some(&file("b")));
        assert_eq!(words(&presets), ["None", "a", "b", "Choose a file…"]);
        assert_eq!(presets.note(), None);
        // One from elsewhere can be chosen again too.
        presets.offer(Some(&file("other")));
        assert_eq!(
            words(&presets),
            ["None", "a", "b", "other", "Choose a file…"]
        );
        presets.listed(
            Ok(PresetList {
                is_cut: true,
                ..list
            }),
            None,
        );
        assert!(presets.note().is_some_and(|note| note.contains("too many")));
        presets.listed(Err("no access".to_owned()), None);
        assert_eq!(words(&presets), ["None", "Choose a file…"]);
        assert!(
            presets
                .note()
                .is_some_and(|note| note.contains("no access"))
        );
    }

    #[test]
    fn test_next_listing_reads_the_folder_once_at_a_time() {
        let mut presets = Presets::default();
        assert!(!presets.next_listing());
        presets.refresh();
        assert!(presets.next_listing() && !presets.next_listing());
        // What changed meanwhile may be missing.
        presets.refresh();
        assert!(!presets.next_listing());
        presets.listed(Ok(PresetList::default()), None);
        assert!(presets.next_listing());
    }

    #[test]
    fn test_next_to_remember_keeps_the_newest_last() {
        let mut presets = Presets::default();
        presets.last_read(Some("a".into()));
        assert!(presets.next_to_remember().is_none() && !presets.is_remembering());
        presets.used(Some("b".into()));
        assert_eq!(presets.next_to_remember(), Some(Some("b".into())));
        presets.used(Some("c".into()));
        presets.used(None);
        assert!(presets.next_to_remember().is_none());
        presets.remembered();
        assert!(presets.is_remembering());
        assert_eq!(presets.next_to_remember(), Some(None));
        presets.remembered();
        assert!(!presets.is_remembering());
        // What was read comes too late.
        presets.last_read(Some("a".into()));
        assert_eq!(presets.last(), Some(&None));
    }

    #[test]
    fn test_shorten_keeps_both_ends() {
        assert_eq!(shorten("Soft"), "Soft");
        let long = format!("Äußerst {} 2", "weich ".repeat(40));
        let short = shorten(&long);
        assert_eq!(short.chars().count(), MAX_NAME);
        assert!(short.starts_with("Äußerst") && short.ends_with(" 2") && short.contains('…'));
    }
}
