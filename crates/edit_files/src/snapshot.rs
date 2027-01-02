//! The snapshots in a project: what the file has for each, and the state that one gives back.

use std::borrow::Cow;
use std::sync::Arc;

use editor_core::sensor::FilterLayout;
use editor_core::snapshot::{Kept, KeptText, LocalTime, Snapshot};
use editor_core::state::State;
use toml::de::{DeTable, DeValue};

use crate::error::{PresetError, ProjectError};
use crate::known::Known;
use crate::preset::{self, CheckedState, KNOWN, Layout, check_snapshot, parse_state};
use crate::state::write_state;
use crate::text::{count_separators, string};

/// The most bytes of a snapshot: the largest state, and as much again for its name.
pub const MAX_BYTES: u64 = 2 * preset::MAX_FILE_BYTES;

/// The most separators in all snapshots together, which limit the memory that checking them takes. A snapshot of the
/// starting chain has about 120.
const MAX_SEPARATORS: usize = 10_000_000;

pub const TOO_MANY: &str = "its snapshots together hold more than a project may";
/// The byte order mark, which a text file can begin with.
const MARK: char = '\u{feff}';

const TOO_LARGE: &str = "a snapshot takes more than 2 MiB, the most it may";
pub const TOO_MANY_EDITS: &str = "it has more than 1,000 edits, the most a project may have";
pub const STATE_TOO_LARGE: &str =
    "its edits and settings take more than 1 MiB, the most a project may have";

/// Checks that snapshots with these contents do not hold too much.
pub fn check_contents<'a>(contents: impl Iterator<Item = &'a str>) -> Result<(), ProjectError> {
    let mut separators = 0;
    for content in contents {
        if content.len() as u64 > MAX_BYTES {
            return Err(ProjectError::TooMuch(TOO_LARGE));
        }
        separators += count_separators(content);
    }
    if separators > MAX_SEPARATORS {
        return Err(ProjectError::TooMuch(TOO_MANY));
    }
    Ok(())
}

/// The snapshot with this number, for which the file has this content. Of its state, only that it is TOML is checked.
/// Otherwise gives what is wrong.
pub fn take_snapshot(number: u16, content: String) -> Result<Snapshot, &'static str> {
    let (name, name_at, time) = {
        let file = DeTable::parse(&content).map_err(|_| "this is not valid TOML")?;
        let get = |name| file.get_ref().get(name);
        let name = get("name").and_then(|name| Some((name.get_ref().as_str()?, name.span())));
        let (name, name_at) = name.ok_or("its name is missing or not a text")?;
        let time = get("time").and_then(|time| local_time(time.get_ref()));
        let time =
            time.ok_or("its time is missing or not a date and time with an offset from UTC")?;
        (Arc::from(name), name_at, time)
    };
    let kept = KeptText {
        content,
        name: Arc::clone(&name),
        name_at,
    };
    Ok(Snapshot::new(number, name, time, Kept::Text(kept.into())))
}

/// The time that this value is. `None` if any part of it is missing.
fn local_time(value: &DeValue<'_>) -> Option<LocalTime> {
    let whole = value.as_datetime()?;
    let (date, time, offset) = (whole.date?, whole.time?, whole.offset?);
    Some(LocalTime {
        year: date.year,
        month: date.month,
        day: date.day,
        hour: time.hour,
        minute: time.minute,
        second: time.second.unwrap_or_default(),
        offset: minutes(&offset.to_string())?,
    })
}

/// How many minutes an offset from UTC is, from the way TOML writes it, such as `+05:30` or `Z`. The `toml` crate gives its own
/// type a name only together with a feature that is not needed otherwise.
fn minutes(offset: &str) -> Option<i16> {
    if offset.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let (hours, minutes) = offset.get(1..)?.split_once(':')?;
    let minutes = 60 * hours.parse::<i16>().ok()? + minutes.parse::<i16>().ok()?;
    Some(if offset.starts_with('-') {
        -minutes
    } else {
        minutes
    })
}

/// What the file is to have for this snapshot of a photo with the filters `layout`. What was read from a file stays as it
/// is, word for word, but for the name if that was changed.
pub fn content<'a>(snapshot: &'a Snapshot, layout: &FilterLayout) -> Cow<'a, str> {
    match &snapshot.kept {
        Kept::State(state) => {
            with_header(&snapshot.name, snapshot.time, &write_state(state, layout)).into()
        }
        Kept::Loaded(text) => with_header(&snapshot.name, snapshot.time, text).into(),
        Kept::Text(kept) if kept.name == snapshot.name => kept.content.as_str().into(),
        Kept::Text(kept) => {
            let (before, after) = kept.content.split_at(kept.name_at.start);
            let after = &after[kept.name_at.len()..];
            format!("{before}{}{after}", string(&snapshot.name)).into()
        }
    }
}

/// This state, written as TOML, below the name and time of its snapshot. Without those three lines, it is the same again
/// byte for byte. A byte order mark stays in front, as TOML allows it nowhere else.
fn with_header(name: &str, time: LocalTime, state: &str) -> String {
    let (mark, state) = state.split_at(if state.starts_with(MARK) {
        MARK.len_utf8()
    } else {
        0
    });
    let name = string(name);
    let clock = time.to_string().replace(' ', "T");
    format!(
        "{mark}name = {name}\ntime = {clock}{}\n\n{state}",
        time.offset_text()
    )
}

/// Whether a snapshot can keep this state word for word. It must be TOML. Only names that are the snapshot's own are then
/// in the way.
pub fn can_keep(state: &str) -> bool {
    take_snapshot(1, with_header("", LocalTime::default(), state)).is_ok()
}

/// The state that this snapshot of a photo with the filters `layout` keeps, without what is faulty in it. That includes
/// edits, settings and versions that this Cahun does not know. Each mistake has its line in the snapshot.
///
/// # Errors
///
/// When it holds more than a project's state may.
pub fn read_snapshot(
    snapshot: &Snapshot,
    layout: &FilterLayout,
) -> Result<CheckedState, ProjectError> {
    read_with(snapshot, layout, &KNOWN)
}

/// The same for a Cahun that has these edits and versions.
fn read_with(
    snapshot: &Snapshot,
    layout: &FilterLayout,
    known: &Known,
) -> Result<CheckedState, ProjectError> {
    let checked = match &snapshot.kept {
        Kept::State(state) => State::clone(state).into(),
        Kept::Text(_) | Kept::Loaded(_) => {
            let content = content(snapshot, layout);
            check_snapshot(content.as_bytes(), known).map_err(state_error)?
        }
    };
    // Cahun can write some things at greater length than they were read.
    let updated = checked.updated.as_ref().map(|updated| &updated.state);
    for state in updated.into_iter().chain([&checked.state]) {
        if write_state(state, layout).len() as u64 > preset::MAX_FILE_BYTES {
            return Err(ProjectError::TooMuch(STATE_TOO_LARGE));
        }
    }
    Ok(checked)
}

/// Whether any of these snapshots of a photo with the filters `layout` keeps exactly this state, to the last bit of each
/// number. One with mistakes keeps none.
pub fn is_kept(state: &State, snapshots: &[Snapshot], layout: &FilterLayout) -> bool {
    // Two states are written the same only if they are the same.
    let text = write_state(state, layout);
    let has_text = |snapshot: &Snapshot| match &snapshot.kept {
        Kept::State(kept) => write_state(kept, layout) == text,
        Kept::Text(kept) => {
            // Most were written by Cahun, and need no parsing if they are the one.
            kept.content.ends_with(&text)
                && kept.content == with_header(&kept.name, snapshot.time, &text)
        }
        Kept::Loaded(kept) => **kept == *text,
    };
    let means_it = |snapshot: &Snapshot| match &snapshot.kept {
        Kept::State(_) => false,
        Kept::Text(kept) => check_snapshot(kept.content.as_bytes(), &KNOWN)
            .is_ok_and(|kept| kept.mistakes.is_empty() && write_state(&kept.state, layout) == text),
        Kept::Loaded(kept) => parse_state(kept.as_bytes(), Layout::Project)
            .is_ok_and(|kept| write_state(&kept, layout) == text),
    };
    snapshots.iter().any(has_text) || snapshots.iter().any(means_it)
}

/// Why the state in a project or a snapshot cannot be used.
pub fn state_error(error: PresetError) -> ProjectError {
    match error {
        PresetError::Mistakes(mistakes) => ProjectError::Mistakes(mistakes),
        PresetError::TooManyEdits => ProjectError::TooMuch(TOO_MANY_EDITS),
        // The others are about files, and about the size, which was checked.
        other => ProjectError::Damaged(other.to_string()),
    }
}

#[cfg(test)]
mod tests;
