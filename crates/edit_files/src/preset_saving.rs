//! Saving a preset, and finding out whether the file that it replaces has comments, which are then lost.

use std::io::ErrorKind;
use std::path::Path;

use editor_core::sensor::FilterLayout;
use editor_core::state::State;
use toml::de::DeTable;

use crate::disk::{Disk, SystemDisk, Temporary};
use crate::error::{PresetError, PresetSaveError};
use crate::preset::{MAX_EDITS, MAX_FILE_BYTES, read_contents};
use crate::state::{goes_in_preset, write_preset_text};

/// What to do about a file that already has the preset's name.
#[derive(Clone, Copy)]
pub enum Existing<'a> {
    /// Leave it, and write nothing.
    Keep,
    /// Replace it if this says that it is the right one, which is asked right before. A link is replaced itself, and not
    /// what it points to.
    ReplaceIf(&'a dyn Fn() -> bool),
}

/// Whether a file has comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comments {
    /// It has none, or none that replacing it would lose.
    None,
    /// It has some.
    Some,
    /// It may have some. It cannot be read, is larger than a preset may be, or is not valid TOML and has a `#`.
    Unknown,
}

/// Saves a preset at `path` that gives other photos this state, without its skipped edits and its compose edits. Where no demosaicing method
/// was chosen, it names the default for the photo's filters, `layout`.
///
/// # Errors
///
/// When there is something at `path` that must stay, the preset would be too large to be read again, or the file cannot
/// be written. What was there is then as it was, and no incomplete file is left.
pub fn write_preset(
    path: &Path,
    state: &State,
    layout: &FilterLayout,
    existing: Existing<'_>,
) -> Result<(), PresetSaveError> {
    write_on(&SystemDisk, path, state, layout, existing)
}

fn write_on(
    disk: &dyn Disk,
    path: &Path,
    state: &State,
    layout: &FilterLayout,
    existing: Existing<'_>,
) -> Result<(), PresetSaveError> {
    let edits = state.chain.edits.iter().filter(|edit| goes_in_preset(edit));
    if edits.count() > MAX_EDITS {
        return Err(PresetSaveError::TooManyEdits);
    }
    let text = write_preset_text(state, layout);
    if text.len() as u64 > MAX_FILE_BYTES {
        return Err(PresetSaveError::TooLarge);
    }
    let path = std::path::absolute(path).map_err(PresetSaveError::Write)?;
    let folder = path.parent().unwrap_or(&path);
    let new = Temporary::with_content(disk, folder, text.as_bytes());
    let new = new.map_err(PresetSaveError::Write)?;
    if let Existing::ReplaceIf(is_right) = existing
        && std::fs::symlink_metadata(&path).is_ok()
    {
        if !is_right() {
            return Err(PresetSaveError::Changed);
        }
        return new.rename(disk, &path).map_err(PresetSaveError::Write);
    }
    match new.rename_to_free(disk, &path) {
        Ok(true) => Ok(()),
        Ok(false) => Err(PresetSaveError::AlreadyExists),
        Err(error) => Err(PresetSaveError::Write(error)),
    }
}

/// Whether the file at `path` has comments that are lost when a preset replaces it. It is not changed.
pub fn find_comments(path: &Path) -> Comments {
    match std::fs::symlink_metadata(path) {
        // Only the link is replaced. The file that it leads to keeps its comments.
        Ok(found) if found.is_symlink() => return Comments::None,
        Err(error) if error.kind() == ErrorKind::NotFound => return Comments::None,
        _ => {}
    }
    match read_contents(path) {
        Ok(contents) => comments_in(&contents),
        Err(PresetError::Read(error)) if error.kind() == ErrorKind::NotFound => Comments::None,
        Err(_) => Comments::Unknown,
    }
}

/// Whether a file with these contents has comments.
fn comments_in(contents: &[u8]) -> Comments {
    if contents.len() as u64 > MAX_FILE_BYTES {
        return Comments::Unknown;
    }
    if !contents.contains(&b'#') {
        return Comments::None;
    }
    let Ok(text) = std::str::from_utf8(contents) else {
        return Comments::Unknown;
    };
    // Where quotes do not match, nobody can say what is inside them.
    if !DeTable::parse_recoverable(text).1.is_empty() {
        return Comments::Unknown;
    }
    if has_comment(text) {
        Comments::Some
    } else {
        Comments::None
    }
}

/// Whether this valid TOML has a comment: a `#` outside quotes. TOML allows it nowhere else.
fn has_comment(text: &str) -> bool {
    let mut rest = text.as_bytes();
    while let Some(at) = rest.iter().position(|b| matches!(b, b'#' | b'"' | b'\'')) {
        if rest[at] == b'#' {
            return true;
        }
        rest = after_quoted(&rest[at..], rest[at]);
    }
    false
}

/// What follows the quoted text that `text` starts with, in any of the four ways that TOML has: in one or three of
/// either quote.
fn after_quoted(text: &[u8], quote: u8) -> &[u8] {
    let three = [quote; 3];
    let is_long = text.starts_with(&three);
    let end = if is_long { &three[..] } else { &three[..1] };
    let mut at = end.len();
    while at < text.len() && !text[at..].starts_with(end) {
        // Only in double quotes does a backslash change what the next character means.
        let is_escape = quote == b'"' && text[at] == b'\\';
        at += if is_escape { 2 } else { 1 };
    }
    let rest = text.get(at + end.len()..).unwrap_or_default();
    // Long text can end with one or two quotes of its own, right before the three that close it.
    let own = rest.iter().take(2).take_while(|b| is_long && **b == quote);
    &rest[own.count()..]
}

#[cfg(test)]
mod tests;
