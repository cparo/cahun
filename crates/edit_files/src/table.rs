//! Reads the settings in one table of a TOML file, and notes every mistake instead of stopping at the
//! first.
//!
//! Each setting is asked for by name. A setting that is missing or wrong gives its default, so that
//! reading can go on; any mistake noted means that the result must not be used.

use std::ops::Range;

use editor_core::setting::{NumberSetting, WholeNumberSetting};
use toml::Spanned;
use toml::de::{DeInteger, DeTable, DeValue};

use crate::error::Mistake;

/// Said of every name and version that this Cahun does not know.
const NEWER: &str = "perhaps from a newer Cahun";

/// The most characters of a file's own text that a message repeats.
const MAX_QUOTED: usize = 40;

/// The mistakes found so far in one file.
pub struct Mistakes {
    /// Where each line after the first starts, in bytes.
    line_starts: Vec<usize>,
    found: Vec<Mistake>,
}

impl Mistakes {
    /// No mistakes yet, in a file with these contents.
    pub fn new(contents: &[u8]) -> Self {
        let newlines = contents.iter().enumerate().filter(|(_, b)| **b == b'\n');
        Self {
            line_starts: newlines.map(|(at, _)| at + 1).collect(),
            found: Vec::new(),
        }
    }

    /// The line, counted from 1, that is this many bytes into the file.
    pub fn line(&self, at: usize) -> usize {
        1 + self.line_starts.partition_point(|start| *start <= at)
    }

    /// Notes a mistake at this many bytes into the file.
    pub fn add(&mut self, at: usize, problem: String) {
        let line = self.line(at);
        self.found.push(Mistake { line, problem });
    }

    /// How many were found so far.
    pub fn count(&self) -> usize {
        self.found.len()
    }

    /// All of them, in the order of their lines.
    pub fn into_sorted(mut self) -> Vec<Mistake> {
        self.found.sort_by_key(|mistake| mistake.line);
        self.found
    }
}

/// One table of the file, while its settings are read.
pub struct Table<'a> {
    entries: &'a DeTable<'a>,
    /// Where the table starts, in bytes. Mistakes about what it lacks are noted there.
    start: usize,
    /// What the table is, to start each message with. Empty for the whole file.
    place: String,
    /// The names asked for so far, which are all those allowed once reading is done.
    known: Vec<&'static str>,
    /// Names that were noted as mistakes already.
    refused: Vec<&'static str>,
}

impl<'a> Table<'a> {
    /// The table with these entries, called `place` in messages.
    pub fn new(entries: &'a DeTable<'a>, span: Range<usize>, place: impl Into<String>) -> Self {
        Self {
            entries,
            start: span.start,
            place: place.into(),
            known: Vec::new(),
            refused: Vec::new(),
        }
    }

    /// Changes what the table is called in messages.
    pub fn rename(&mut self, place: impl Into<String>) {
        self.place = place.into();
    }

    /// What the table is called in messages.
    pub fn place(&self) -> &str {
        &self.place
    }

    /// The value with this name, if there is one.
    pub fn get(&mut self, name: &'static str) -> Option<&'a Spanned<DeValue<'a>>> {
        if !self.known.contains(&name) {
            self.known.push(name);
        }
        self.entries.get(name)
    }

    /// Notes each of these names that the table has, as a setting that Cahun knows but that is not allowed here.
    pub fn refuse(&mut self, mistakes: &mut Mistakes, names: &[&'static str], reason: &str) {
        for name in names {
            if let Some(value) = self.entries.get(*name) {
                let problem = format!("{name:?} is not allowed here, {reason}");
                self.add_at(mistakes, value.span().start, &problem);
                self.refused.push(name);
            }
        }
    }

    /// Notes a mistake about the whole table.
    pub fn add_mistake(&self, mistakes: &mut Mistakes, problem: &str) {
        self.add_at(mistakes, self.start, problem);
    }

    /// Notes that a value with this name is missing, and what it must be.
    pub fn add_missing(&self, mistakes: &mut Mistakes, name: &str, allowed: &str) {
        self.add_mistake(
            mistakes,
            &format!("{name:?} is missing, and must be {allowed}"),
        );
    }

    /// Notes that the value with this name is not one of those allowed.
    pub fn add_wrong(
        &self,
        mistakes: &mut Mistakes,
        name: &str,
        value: &Spanned<DeValue<'_>>,
        allowed: &str,
    ) {
        let shown = describe(value.get_ref());
        self.add_at(
            mistakes,
            value.span().start,
            &format!("{name:?} is {shown}, but must be {allowed}"),
        );
    }

    /// Notes that the value with this name is not known, and which ones are.
    pub fn add_unknown(
        &self,
        mistakes: &mut Mistakes,
        name: &str,
        value: &Spanned<DeValue<'_>>,
        allowed: &str,
    ) {
        let shown = describe(value.get_ref());
        self.add_at(
            mistakes,
            value.span().start,
            &format!("{name:?} is {shown}, which is unknown, {NEWER}; it must be {allowed}"),
        );
    }

    /// Notes a mistake at this many bytes into the file.
    pub fn add_at(&self, mistakes: &mut Mistakes, at: usize, problem: &str) {
        let problem = if self.place.is_empty() {
            problem.to_owned()
        } else {
            format!("{}: {problem}", self.place)
        };
        mistakes.add(at, problem);
    }

    /// The setting with this name, which is a number.
    pub fn number(
        &mut self,
        mistakes: &mut Mistakes,
        name: &'static str,
        setting: &NumberSetting,
    ) -> f32 {
        let Some(value) = self.get(name) else {
            return setting.default;
        };
        to_setting(value.get_ref(), setting).unwrap_or_else(|| {
            self.add_wrong(mistakes, name, value, &setting.to_string());
            setting.default
        })
    }

    /// The setting with this name, which is a whole number.
    pub fn whole_number(
        &mut self,
        mistakes: &mut Mistakes,
        name: &'static str,
        setting: &WholeNumberSetting,
    ) -> u8 {
        let Some(value) = self.get(name) else {
            return setting.default;
        };
        let number = to_number(value.get_ref()).and_then(|number| setting.check(number));
        number.unwrap_or_else(|| {
            self.add_wrong(mistakes, name, value, &setting.to_string());
            setting.default
        })
    }

    /// The setting with this name, which is on or off.
    pub fn switch(&mut self, mistakes: &mut Mistakes, name: &'static str, default: bool) -> bool {
        let Some(value) = self.get(name) else {
            return default;
        };
        value.get_ref().as_bool().unwrap_or_else(|| {
            self.add_wrong(mistakes, name, value, "true or false");
            default
        })
    }

    /// The setting with this name, which is one of several texts.
    pub fn choice<T: Copy>(
        &mut self,
        mistakes: &mut Mistakes,
        name: &'static str,
        choices: &[(&str, T)],
        default: T,
    ) -> T {
        let Some(value) = self.get(name) else {
            return default;
        };
        let text = value.get_ref().as_str();
        if let Some((_, chosen)) = choices.iter().find(|(choice, _)| Some(*choice) == text) {
            return *chosen;
        }
        let allowed = quoted_list(choices.iter().map(|(choice, _)| *choice), "or");
        if text.is_some() {
            self.add_unknown(mistakes, name, value, &allowed);
        } else {
            self.add_wrong(mistakes, name, value, &allowed);
        }
        default
    }

    /// The table's "version", or 1 if there is none or it is no whole number. `None` if this Cahun has
    /// no such version, and so cannot know what else the table may hold.
    pub fn version(&mut self, mistakes: &mut Mistakes, versions: &[u32]) -> Option<u32> {
        let Some(value) = self.get("version") else {
            return Some(1);
        };
        let allowed = list(versions.iter().map(u32::to_string), "or");
        match to_whole_number(value.get_ref()) {
            Some(number) => {
                let known = versions.iter().find(|known| f64::from(**known) == number);
                if known.is_none() {
                    self.add_unknown(mistakes, "version", value, &allowed);
                }
                known.copied()
            }
            None => {
                self.add_wrong(mistakes, "version", value, &allowed);
                Some(1)
            }
        }
    }

    /// The table's "version", if that is a whole number.
    pub fn whole_version(&mut self) -> Option<f64> {
        to_whole_number(self.get("version")?.get_ref())
    }

    /// Notes that the table's "version" was removed, in these words.
    pub fn add_removed(&mut self, mistakes: &mut Mistakes, problem: &str) {
        if let Some(value) = self.get("version") {
            let shown = describe(value.get_ref());
            let problem = format!("\"version\" is {shown}, {problem}");
            self.add_at(mistakes, value.span().start, &problem);
        }
    }

    /// Notes every name in the table that was never asked for.
    pub fn finish(self, mistakes: &mut Mistakes) {
        for name in self.entries.keys() {
            let text = name.get_ref().as_ref();
            if !self.known.contains(&text) && !self.refused.contains(&text) {
                let allowed = if self.known.is_empty() {
                    "nothing is allowed here yet".to_owned()
                } else {
                    let names = quoted_list(self.known.iter().copied(), "and");
                    format!("the names allowed here are {names}")
                };
                let problem = format!("{} is unknown, {NEWER}; {allowed}", quote(name.get_ref()));
                self.add_at(mistakes, name.span().start, &problem);
            }
        }
    }
}

/// The value as a number, whether it is written as `1` or `1.0`. `None` if it is something else.
pub fn to_number(value: &DeValue<'_>) -> Option<f64> {
    match value {
        DeValue::Integer(number) => Some(integer_to_number(number)),
        DeValue::Float(number) => number.as_str().parse().ok(),
        _ => None,
    }
}

/// The value as a number that this setting may have. `None` if it is something else.
pub fn to_setting(value: &DeValue<'_>, setting: &NumberSetting) -> Option<f32> {
    setting.check(to_number(value)? as f32).ok()
}

/// An integer of any size. TOML allows no sign before one that is not decimal.
fn integer_to_number(number: &DeInteger<'_>) -> f64 {
    let parsed = match number.radix() {
        10 => number.as_str().parse().ok(),
        radix => u128::from_str_radix(number.as_str(), radix)
            .ok()
            .map(|number| number as f64),
    };
    // Only numbers too large for the type cannot be parsed.
    parsed.unwrap_or(f64::INFINITY)
}

/// The value as a whole number, whether it is written as `1` or `1.0`. `None` if it is something else.
pub fn to_whole_number(value: &DeValue<'_>) -> Option<f64> {
    to_number(value).filter(|number| number.fract() == 0.0)
}

/// What a value is, for a message: the value itself if it is short enough, or its type.
pub fn describe(value: &DeValue<'_>) -> String {
    match value {
        DeValue::String(text) => quote(text),
        DeValue::Integer(number) => shorten(&number.to_string()),
        DeValue::Float(number) => shorten(number.as_str()),
        DeValue::Boolean(value) => value.to_string(),
        DeValue::Datetime(_) => "a date or time".to_owned(),
        DeValue::Array(_) => "a list".to_owned(),
        DeValue::Table(_) => "a table".to_owned(),
    }
}

/// The start of a file's text in quotes, with characters that could disturb a terminal escaped.
pub fn quote(text: &str) -> String {
    format!("{:?}", shorten(text))
}

/// The start of a text, and dots if there was more.
fn shorten(text: &str) -> String {
    match text.char_indices().nth(MAX_QUOTED) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text.to_owned(),
    }
}

/// The names in quotes, as a list for a message.
pub fn quoted_list<'n>(names: impl Iterator<Item = &'n str>, last: &str) -> String {
    list(names.map(|name| format!("{name:?}")), last)
}

/// The items as a list for a message, with the word `last` before the last one.
fn list(items: impl Iterator<Item = String>, last: &str) -> String {
    let items: Vec<String> = items.collect();
    match items.as_slice() {
        [before @ .., end] if !before.is_empty() => {
            format!("{} {last} {end}", before.join(", "))
        }
        _ => items.concat(),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    const SETTING: NumberSetting = NumberSetting {
        min: 0.0,
        max: 300.0,
        default: 7.0,
    };

    /// Reads each entry of a file with `read`, and gives the results with the problems found.
    fn read_all<T>(
        contents: &str,
        names: &[&'static str],
        read: impl Fn(&mut Table<'_>, &mut Mistakes, &'static str) -> T,
    ) -> Result<(Vec<T>, Vec<String>), Box<dyn Error>> {
        let entries = DeTable::parse(contents)?;
        let mut mistakes = Mistakes::new(contents.as_bytes());
        let mut table = Table::new(entries.get_ref(), entries.span(), "");
        let values = names
            .iter()
            .map(|name| read(&mut table, &mut mistakes, name))
            .collect();
        table.finish(&mut mistakes);
        let found = mistakes.into_sorted();
        Ok((values, found.iter().map(Mistake::to_string).collect()))
    }

    #[test]
    fn test_number_reads_every_way_to_write_one() -> Result<(), Box<dyn Error>> {
        let (values, mistakes) = read_all(
            "a = 1\nb = 1.0\nc = +2_0\nd = 0x10\ne = 1e2",
            &["a", "b", "c", "d", "e", "missing"],
            |table, mistakes, name| table.number(mistakes, name, &SETTING),
        )?;
        assert_eq!(values, [1.0, 1.0, 20.0, 16.0, 100.0, 7.0]);
        assert!(mistakes.is_empty(), "{mistakes:?}");
        Ok(())
    }

    #[test]
    fn test_number_notes_every_wrong_value() -> Result<(), Box<dyn Error>> {
        let huge = format!("0x{}", "f".repeat(99));
        let wrong = ["-1", "1e999", "nan", "inf", &huge, "\"1\"", "[1]", "true"];
        for value in wrong {
            let (values, mistakes) = read_all(
                &format!("\na = {value}"),
                &["a"],
                |table, mistakes, name| table.number(mistakes, name, &SETTING),
            )?;
            assert_eq!(values, [7.0], "{value}");
            let [mistake] = mistakes.as_slice() else {
                return Err(format!("{value}: {mistakes:?}").into());
            };
            assert!(mistake.starts_with("line 2: \"a\" is "), "{mistake}");
            assert!(mistake.ends_with(", but must be a number from 0 to 300"));
        }
        Ok(())
    }

    #[test]
    fn test_whole_number_accepts_no_fractions() -> Result<(), Box<dyn Error>> {
        const QUALITY: WholeNumberSetting = WholeNumberSetting {
            min: 1,
            max: 100,
            default: 95,
        };
        let (values, mistakes) = read_all(
            "a = 1\nb = 100.0\nc = 80.5\nd = 0\ne = \"90\"",
            &["a", "b", "c", "d", "e", "missing"],
            |table, mistakes, name| table.whole_number(mistakes, name, &QUALITY),
        )?;
        assert_eq!(values, [1, 100, 95, 95, 95, 95]);
        assert_eq!(
            mistakes,
            [
                "line 3: \"c\" is 80.5, but must be a whole number from 1 to 100",
                "line 4: \"d\" is 0, but must be a whole number from 1 to 100",
                "line 5: \"e\" is \"90\", but must be a whole number from 1 to 100",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_choice_tells_unknown_from_wrong() -> Result<(), Box<dyn Error>> {
        let (values, mistakes) = read_all(
            "a = \"two\"\nb = \"three\"\nc = 2",
            &["a", "b", "c", "missing"],
            |table, mistakes, name| table.choice(mistakes, name, &[("one", 1), ("two", 2)], 1),
        )?;
        assert_eq!(values, [2, 1, 1, 1]);
        assert_eq!(
            mistakes,
            [
                "line 2: \"b\" is \"three\", which is unknown, perhaps from a newer Cahun; it must be \
                 \"one\" or \"two\"",
                "line 3: \"c\" is 2, but must be \"one\" or \"two\"",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_version_is_1_unless_it_says_otherwise() -> Result<(), Box<dyn Error>> {
        for (contents, version, count) in [
            ("", Some(1), 0),
            ("version = 1.0", Some(1), 0),
            ("version = 3", Some(3), 0),
            ("version = 2", None, 1),
            ("version = -1", None, 1),
            ("version = 1.5", Some(1), 1),
            ("version = \"3\"", Some(1), 1),
        ] {
            let (versions, mistakes) = read_all(contents, &["version"], |table, mistakes, _| {
                table.version(mistakes, &[1, 3])
            })?;
            assert_eq!(versions, [version], "{contents}");
            assert_eq!(mistakes.len(), count, "{contents}: {mistakes:?}");
        }
        Ok(())
    }

    #[test]
    fn test_finish_notes_unknown_names_safely() -> Result<(), Box<dyn Error>> {
        let long = "x".repeat(1000);
        let contents = format!("a = 1\n\"\\u001b[2K\\u202e\" = 1\n{long} = 1");
        let (_, mistakes) = read_all(&contents, &["a", "b", "c"], |table, _, name| {
            table.get(name).is_some()
        })?;
        let rest = "is unknown, perhaps from a newer Cahun; the names allowed here are \"a\", \"b\" and \"c\"";
        assert_eq!(
            mistakes,
            [
                format!("line 2: \"\\u{{1b}}[2K\\u{{202e}}\" {rest}"),
                format!("line 3: \"{}...\" {rest}", "x".repeat(40)),
            ]
        );
        Ok(())
    }
}
