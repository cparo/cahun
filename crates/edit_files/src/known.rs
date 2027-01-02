//! Which edits and versions this Cahun has, and which it had once.
//! `docs/architecture/editing.md` "Removing released edits" has the rules.

use crate::preset::EditFormat;
use crate::table::{Mistakes, Table};

/// What a Cahun knows. Reading takes it as a value, so that tests can read as a Cahun that knows more or less.
#[derive(Clone, Copy)]
pub struct Known {
    /// Every kind of edit.
    pub edits: &'static [EditFormat],
    /// Every version that was removed after it was in a release.
    pub removed: &'static [Removal],
}

/// A version of an edit, a step of the sensor stage or a demosaicing method that was removed.
pub struct Removal {
    /// The edit's `type`, the step's name or the method's.
    pub of: &'static str,
    /// The version.
    pub version: u32,
    /// The release that no longer had it.
    pub release: &'static str,
}

/// How versions are read.
#[derive(Clone, Copy)]
pub struct Versions {
    /// Every version that was removed.
    pub removed: &'static [Removal],
    /// Whether the current version takes the place of a removed one. Otherwise a removed one is a mistake.
    pub uses_current: bool,
}

impl Versions {
    /// The table's "version", or 1 if there is none or it is no whole number. `known` are the versions of `of` that this
    /// Cahun has, the current one last. `None` if the version is not one of them, and so nobody knows what else the table
    /// may hold.
    pub fn read(
        &self,
        table: &mut Table<'_>,
        mistakes: &mut Mistakes,
        of: &str,
        known: &[u32],
    ) -> Option<u32> {
        let found = table.whole_version();
        let removal = self.removed.iter().find(|removal| {
            removal.of == of && found.is_some_and(|found| found == f64::from(removal.version))
        });
        match (removal, known.last()) {
            (Some(_), Some(current)) if self.uses_current => Some(*current),
            (Some(Removal { release, .. }), Some(current)) => {
                let problem = format!(
                    "which is no longer supported since Cahun {release}; the current version is {current}"
                );
                table.add_removed(mistakes, &problem);
                None
            }
            _ => table.version(mistakes, known),
        }
    }
}
