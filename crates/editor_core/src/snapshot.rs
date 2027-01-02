//! The snapshots of a project: named copies of its state.

use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use crate::state::State;

/// A date and time as the clocks showed it somewhere, and how far those were from UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    /// The year, with up to four digits.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
    /// The hour, from 0 to 23.
    pub hour: u8,
    /// The minute.
    pub minute: u8,
    /// The second.
    pub second: u8,
    /// How many minutes the clocks were ahead of UTC.
    pub offset: i16,
}

/// A date that exists, as a project with any other could not be read.
impl Default for LocalTime {
    fn default() -> Self {
        Self {
            year: 2000,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            offset: 0,
        }
    }
}

impl LocalTime {
    /// The offset from UTC as hours and minutes, such as `+05:30`.
    pub fn offset_text(&self) -> String {
        let sign = if self.offset < 0 { '-' } else { '+' };
        let minutes = self.offset.unsigned_abs();
        format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

/// The date and time without the offset, such as `2027-01-02 15:04:05`.
impl fmt::Display for LocalTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            offset: _,
        } = self;
        write!(
            f,
            "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"
        )
    }
}

/// A named copy of a project's state.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    number: u16,
    /// What the user calls it. It can be empty, and can have any character.
    pub name: Arc<str>,
    /// When it was taken.
    pub time: LocalTime,
    /// The state.
    pub kept: Kept,
}

impl Snapshot {
    /// The name of the one that keeps a state whose faulty parts were left out when the project was opened.
    pub const IGNORED: &str = "contains unrecognized edits which were ignored on load";

    /// The name of the one that keeps a state in which current versions took the place of removed ones then.
    pub const UPDATED: &str = "contains edits which were updated on load";

    /// The snapshot with this number in its project.
    pub fn new(number: u16, name: Arc<str>, time: LocalTime, kept: Kept) -> Self {
        Self {
            number,
            name,
            time,
            kept,
        }
    }

    /// Tells it from the others of the project.
    pub fn number(&self) -> u16 {
        self.number
    }
}

/// How a snapshot has its state.
#[derive(Debug, Clone, PartialEq)]
pub enum Kept {
    /// It was taken since the project was opened.
    State(Arc<State>),
    /// It was read from the project's file.
    Text(Arc<KeptText>),
    /// It was taken of what the project's file had for its state, word for word, since that has mistakes.
    Loaded(Arc<str>),
}

/// What the file of a project has for a snapshot, word for word. The crate that reads projects knows what it means. It may
/// be wrong, or unknown to this Cahun, which matters only once the snapshot is restored.
#[derive(Debug, PartialEq, Eq)]
pub struct KeptText {
    /// All of it, with the name and the time.
    pub content: String,
    /// The name in it.
    pub name: Arc<str>,
    /// Where that is.
    pub name_at: Range<usize>,
}

/// The snapshots of one project, in the order of their numbers. A copy takes next to no memory.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshots(Arc<Vec<Snapshot>>);

impl Snapshots {
    /// The highest number, and so the most snapshots, that a project can have.
    pub const MOST: u16 = 9999;

    /// These snapshots. `None` if their numbers do not rise from 1 to at most [`MOST`](Self::MOST).
    pub fn new(snapshots: Vec<Snapshot>) -> Option<Self> {
        let mut last = 0;
        let is_right = snapshots.iter().all(|snapshot| {
            let rises = snapshot.number > last && snapshot.number <= Self::MOST;
            last = snapshot.number;
            rises
        });
        is_right.then(|| Self(Arc::new(snapshots)))
    }

    /// All of them, the oldest first.
    pub fn all(&self) -> &[Snapshot] {
        &self.0
    }

    /// The one with this number.
    pub fn get(&self, number: u16) -> Option<&Snapshot> {
        Some(&self.0[self.place(number)?])
    }

    fn place(&self, number: u16) -> Option<usize> {
        self.0.binary_search_by_key(&number, Snapshot::number).ok()
    }

    /// Whether there can be no other.
    pub fn is_full(&self) -> bool {
        self.0.len() >= usize::from(Self::MOST)
    }

    /// Adds one that keeps this state, unless there can be no other. If the highest number is taken, all are numbered
    /// again.
    pub fn add(&mut self, name: &str, time: LocalTime, state: State) {
        self.add_kept(name, time, Kept::State(Arc::new(state)));
    }

    /// The same for a state that is kept in this way.
    pub fn add_kept(&mut self, name: &str, time: LocalTime, kept: Kept) {
        if self.is_full() {
            return;
        }
        let snapshots = Arc::make_mut(&mut self.0);
        if snapshots.last().is_some_and(|s| s.number == Self::MOST) {
            for (number, snapshot) in (1..).zip(snapshots.iter_mut()) {
                snapshot.number = number;
            }
        }
        let number = snapshots.last().map_or(1, |last| last.number + 1);
        snapshots.push(Snapshot::new(number, name.into(), time, kept));
    }

    /// Gives the one with this number another name. Gives whether that changed anything.
    pub fn rename(&mut self, number: u16, name: &str) -> bool {
        let place = self.place(number);
        let place = place.filter(|place| *self.0[*place].name != *name);
        if let Some(place) = place {
            Arc::make_mut(&mut self.0)[place].name = name.into();
        }
        place.is_some()
    }

    /// Removes the one with this number. Gives whether there was one.
    pub fn delete(&mut self, number: u16) -> bool {
        let place = self.place(number);
        if let Some(place) = place {
            Arc::make_mut(&mut self.0).remove(place);
        }
        place.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(number: u16) -> Snapshot {
        let kept = Kept::State(Arc::default());
        Snapshot::new(number, "a".into(), LocalTime::default(), kept)
    }

    fn numbers(snapshots: &Snapshots) -> Vec<u16> {
        snapshots.all().iter().map(Snapshot::number).collect()
    }

    #[test]
    fn test_local_time_shows_every_part() {
        let time = LocalTime {
            year: 2027,
            month: 1,
            day: 2,
            hour: 3,
            minute: 4,
            second: 5,
            offset: -570,
        };
        assert_eq!(time.to_string(), "2027-01-02 03:04:05");
        assert_eq!(time.offset_text(), "-09:30");
        for (offset, text) in [(0, "+00:00"), (825, "+13:45"), (-1, "-00:01")] {
            assert_eq!(LocalTime { offset, ..time }.offset_text(), text);
        }
    }

    #[test]
    fn test_new_accepts_only_rising_numbers() {
        for (numbers, expected) in [
            (vec![], true),
            (vec![1, 7, 9999], true),
            (vec![0], false),
            (vec![10_000], false),
            (vec![2, 1], false),
            (vec![3, 3], false),
        ] {
            let snapshots = Snapshots::new(numbers.iter().copied().map(snapshot).collect());
            assert_eq!(snapshots.is_some(), expected, "{numbers:?}");
        }
    }

    #[test]
    fn test_add_rename_and_delete_touch_one() -> Result<(), &'static str> {
        let mut snapshots = Snapshots::new(vec![snapshot(2), snapshot(5)]).ok_or("refused")?;
        let before = snapshots.clone();
        // Two may share a name.
        snapshots.add("a", LocalTime::default(), State::default());
        assert_eq!(numbers(&snapshots), [2, 5, 6]);
        assert!(snapshots.rename(5, ""));
        assert!(!snapshots.rename(5, "") && !snapshots.rename(4, "b"));
        let names: Vec<&str> = snapshots.all().iter().map(|s| &*s.name).collect();
        assert_eq!(names, ["a", "", "a"]);
        assert!(snapshots.delete(2) && !snapshots.delete(2));
        assert_eq!(numbers(&snapshots), [5, 6]);
        assert!(snapshots.get(2).is_none() && snapshots.get(6).is_some());
        // Whoever had them still has the old ones.
        assert_eq!(numbers(&before), [2, 5]);
        Ok(())
    }

    #[test]
    fn test_add_numbers_again_after_the_highest_and_stops_when_full() -> Result<(), &'static str> {
        let mut snapshots = Snapshots::new(vec![snapshot(7), snapshot(9999)]).ok_or("refused")?;
        snapshots.add("b", LocalTime::default(), State::default());
        assert_eq!(numbers(&snapshots), [1, 2, 3]);
        let all = (1..=Snapshots::MOST).map(snapshot).collect();
        let mut snapshots = Snapshots::new(all).ok_or("refused")?;
        assert!(snapshots.is_full());
        snapshots.add("b", LocalTime::default(), State::default());
        assert_eq!(snapshots.all().len(), 9999);
        // With a gap, there is room again.
        snapshots.delete(3);
        snapshots.add("b", LocalTime::default(), State::default());
        assert_eq!(numbers(&snapshots), (1..=9999).collect::<Vec<u16>>());
        Ok(())
    }
}
