//! The part of `cargo xtask pr-check` about baselines: a pull request description must name every
//! baseline and threshold that the pull request changes. The rule is in
//! docs/architecture/tooling.md "Pull request checks".

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use crate::pr_check::{Change, DESCRIPTION, History, names};
use crate::project::{BASELINES_DIR, THRESHOLDS_FILE};
use crate::repo::Problem;

/// The ending of a baseline's file name.
const ENDING: &str = ".baseline";

/// What a line that declares a replaced baseline must say.
const NEW_BASELINE: &str = "new baseline";

/// The threshold that every baseline starts with.
const START: &str = "0";

/// The name of the baseline at this path, if it is one.
fn baseline_name(path: &str) -> Option<&str> {
    path.strip_prefix(BASELINES_DIR)?.strip_suffix(ENDING)
}

/// The number for each name in a list of thresholds, as it is written there.
fn thresholds(list: &str) -> BTreeMap<&str, &str> {
    let lines = list
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty());
    lines
        .map(|line| line.split_once(' ').unwrap_or((line, "")))
        .map(|(name, number)| (name, number.trim()))
        .collect()
}

/// The list of thresholds before and after the change, empty where there is none. `None` if the
/// change does not touch it.
fn lists(
    history: &dyn History,
    base: &str,
    head: &str,
    changes: &[Change],
) -> Result<Option<(String, String)>> {
    let (mut old, mut new) = (false, false);
    for change in changes {
        let (from, to) = match change {
            Change::Added(path) => (None, Some(path)),
            Change::Modified(path) => (Some(path), Some(path)),
            Change::Deleted(path) => (Some(path), None),
            Change::Renamed { from, to } => (Some(from), Some(to)),
        };
        old |= from.is_some_and(|path| path == THRESHOLDS_FILE);
        new |= to.is_some_and(|path| path == THRESHOLDS_FILE);
    }
    if !old && !new {
        return Ok(None);
    }
    let read = |exists: bool, rev: &str| match exists {
        true => history.file_at(rev, THRESHOLDS_FILE),
        false => Ok(String::new()),
    };
    Ok(Some((read(old, base)?, read(new, head)?)))
}

/// Reports every changed baseline and threshold that the description `body` does not name.
///
/// - An added or removed baseline, or line of the list, needs its name.
/// - A replaced baseline needs a line with its name and "new baseline".
/// - Any other changed threshold, and a new one above 0, needs a line with its name and new number.
///
/// So naming a baseline for one of two changes to it does not hide the other.
pub fn check(
    history: &dyn History,
    base: &str,
    head: &str,
    changes: &[Change],
    body: &str,
) -> Result<Vec<Problem>> {
    let (mut named, mut replaced) = (BTreeSet::new(), BTreeSet::new());
    for change in changes {
        match change {
            Change::Added(path) | Change::Deleted(path) => named.extend(baseline_name(path)),
            Change::Modified(path) => replaced.extend(baseline_name(path)),
            Change::Renamed { from, to } => {
                named.extend(
                    [from, to]
                        .into_iter()
                        .filter_map(|path| baseline_name(path)),
                );
            }
        }
    }
    let lists = lists(history, base, head, changes)?.unwrap_or_default();
    let (old, new) = (thresholds(&lists.0), thresholds(&lists.1));
    let mut changed = BTreeMap::new();
    for name in old.keys().chain(new.keys()).copied() {
        match (old.get(name), new.get(name)) {
            (Some(old), Some(new)) if old == new => {}
            (None, Some(&START)) | (_, None) => {
                named.insert(name);
            }
            (_, Some(number)) => {
                changed.insert(name, *number);
            }
        }
    }

    // Case does not matter in "new baseline". Names and numbers are in lower case.
    let body = body.to_lowercase();
    let on_a_line = |name: &str, what: &str| {
        body.lines()
            .any(|line| names(line, name) && names(line, &what.to_lowercase()))
    };
    let mut missing = Vec::new();
    for name in named {
        if !names(&body, name) {
            missing.push(format!(
                "must name `{name}`, a baseline or threshold that is added or removed"
            ));
        }
    }
    for name in replaced {
        if !on_a_line(name, NEW_BASELINE) {
            missing.push(format!(
                "must say on one line that `{name}` has a \"{NEW_BASELINE}\", and who decided"
            ));
        }
    }
    for (name, number) in changed {
        if !on_a_line(name, number) {
            missing.push(format!(
                "must give on one line `{name}` and its new threshold, {number}, and who decided"
            ));
        }
    }
    let problem = |message| Problem::in_file(DESCRIPTION, message);
    Ok(missing.into_iter().map(problem).collect())
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use anyhow::bail;

    use super::*;

    /// A history in which only the list of thresholds can be read.
    struct Lists {
        base: &'static str,
        head: &'static str,
    }

    impl History for Lists {
        fn merge_base(&self, _: &str, _: &str) -> Result<String> {
            bail!("not needed")
        }
        fn name_status(&self, _: &str, _: &str) -> Result<String> {
            bail!("not needed")
        }
        fn diff(&self, _: &str, _: &str, _: &str, _: &str) -> Result<String> {
            bail!("not needed")
        }
        fn file_at(&self, rev: &str, path: &str) -> Result<String> {
            match (rev, path) {
                ("base", THRESHOLDS_FILE) => Ok(self.base.to_owned()),
                ("head", THRESHOLDS_FILE) => Ok(self.head.to_owned()),
                _ => bail!("no such file"),
            }
        }
    }

    fn baseline(name: &str) -> String {
        format!("{BASELINES_DIR}{name}{ENDING}")
    }

    /// How many problems there are with each of these descriptions.
    fn counts(lists: &Lists, changes: &[Change], bodies: &[&str]) -> Result<Vec<usize>> {
        let problems = |body: &&str| Ok(check(lists, "base", "head", changes, body)?.len());
        bodies.iter().map(problems).collect()
    }

    #[test]
    fn test_check_needs_each_replaced_baseline_and_changed_threshold() -> Result<(), Box<dyn Error>>
    {
        let lists = Lists {
            base: "# Old comment\nedge-1 0\nedge-10 0\nsoft-1 1e-9\n",
            head: "# New comment\n\nedge-1 2.5e-7\nedge-10 0\nsoft-1 1e-9\n",
        };
        let changes = [
            Change::Modified(THRESHOLDS_FILE.into()),
            Change::Modified(baseline("edge-1")),
            Change::Modified(baseline("soft-1")),
            Change::Modified("crates/baselines/src/case.rs".into()),
        ];
        let bodies = [
            "- `edge-1`: New baseline, threshold raised from 0e0 to 2.5e-7.\n- soft-1: new baseline",
            // Each of the three is missing once.
            "- `edge-1`: new baseline, threshold raised.\n- soft-1: new baseline",
            "- `edge-1`: threshold 2.5e-7.\n- soft-1: new baseline",
            "- `edge-1`: new baseline, threshold raised to 2.5e-7.",
            // Another name, another number, and what belongs together on two lines.
            "- `edge-10`: new baseline, threshold 2.5e-7.\n- soft-1: new baseline",
            "- `edge-1`: new baseline, threshold 2.5e-70.\n- soft-1: new baseline",
            "- `edge-1`:\nnew baseline, threshold 2.5e-7.\n- soft-1: new baseline",
            "",
        ];
        let found = counts(&lists, &changes, &bodies)?;
        assert_eq!(found, [0, 1, 1, 1, 2, 1, 2, 3]);
        Ok(())
    }

    #[test]
    fn test_check_needs_the_names_of_added_and_removed_ones() -> Result<(), Box<dyn Error>> {
        let lists = Lists {
            base: "gone-1 0\nkept-1 0\nonly-line 0\n",
            head: "kept-1 0\nnew-1 0\nnew-2 1e-6\n",
        };
        let changes = [
            Change::Modified(THRESHOLDS_FILE.into()),
            Change::Added(baseline("new-1")),
            Change::Added(baseline("new-2")),
            Change::Deleted(baseline("gone-1")),
            Change::Renamed {
                from: baseline("from-1"),
                to: baseline("to-1"),
            },
        ];
        let all = "| new-1 |\n| new-2 | 1e-6 |\n gone-1, only-line, from-1, to-1.";
        let mut bodies = vec![all.to_owned()];
        for name in ["new-1", "1e-6", "gone-1", "only-line", "from-1", "to-1"] {
            bodies.push(all.replace(name, ""));
        }
        let bodies: Vec<&str> = bodies.iter().map(String::as_str).collect();
        assert_eq!(counts(&lists, &changes, &bodies)?, [0, 1, 1, 1, 1, 1, 1]);
        Ok(())
    }

    #[test]
    fn test_check_reads_a_new_or_removed_list() -> Result<(), Box<dyn Error>> {
        let lists = Lists {
            base: "a-1 0\n",
            head: "a-1 0\n",
        };
        for change in [
            Change::Added(THRESHOLDS_FILE.into()),
            Change::Deleted(THRESHOLDS_FILE.into()),
        ] {
            assert_eq!(counts(&lists, &[change], &["a-1", "b"])?, [0, 1]);
        }
        Ok(())
    }

    #[test]
    fn test_check_passes_without_changes_to_either() -> Result<(), Box<dyn Error>> {
        let lists = Lists { base: "", head: "" };
        let changes = [Change::Modified("crates/baselines/src/case.rs".into())];
        assert_eq!(counts(&lists, &changes, &[""])?, [0]);
        Ok(())
    }
}
