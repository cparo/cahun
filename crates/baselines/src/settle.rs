//! Writes down what a person decided on one flagged change.
//!
//! Only a person chooses an outcome (`docs/architecture/baselines.md` "Flagged changes"). So nothing here
//! proposes one, has a default, or settles more than the one baseline it is given.

use std::path::PathBuf;

use crate::case::{Case, THRESHOLDS_FILE, threshold_in};
use crate::comparison::{Comparison, Difference, is_reference_system};
use crate::error::BaselineError;
use crate::output::Output;
use crate::{review, store};

/// What a person decided on a flagged change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The change is not wanted. The baseline and the threshold stay.
    Reject,
    /// The threshold is raised to the accepted difference. The baseline stays.
    NewThreshold,
    /// The new output becomes the baseline. The threshold is carried over.
    NewBaseline,
    /// The new output becomes the baseline, and the threshold is raised to the accepted difference.
    NewBoth,
}

impl Outcome {
    /// The outcome that this word stands for on the command line.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "reject" => Some(Self::Reject),
            "new-threshold" => Some(Self::NewThreshold),
            "new-baseline" => Some(Self::NewBaseline),
            "new-both" => Some(Self::NewBoth),
            _ => None,
        }
    }
}

/// The files that matter to one baseline.
struct Files {
    /// The baseline itself.
    baseline: PathBuf,
    /// The list of thresholds.
    thresholds: PathBuf,
    /// The record of what the last review showed.
    shown: PathBuf,
}

/// Changes the files of the baseline `name` as the outcome says, and gives what to tell the person.
///
/// # Errors
///
/// When there is no such baseline, its change is not flagged or was not shown as it is now, the outcome does not
/// suit it, or a file cannot be read or written.
pub fn settle(name: &str, outcome: Outcome) -> Result<String, BaselineError> {
    let case = Case::named(name)?;
    // Elsewhere, unchanged code may give slightly different output, which must not get into either file.
    if outcome != Outcome::Reject && !is_reference_system() {
        return Err(BaselineError::OtherSystem);
    }
    let files = Files {
        baseline: case.path(),
        thresholds: THRESHOLDS_FILE.into(),
        shown: review::record_path(&review::folder(), name),
    };
    settle_in(&files, case.name, outcome, || case.render())
}

/// [`settle`] with these files and this way to get the new output.
fn settle_in(
    files: &Files,
    name: &'static str,
    outcome: Outcome,
    render: impl FnOnce() -> Result<Output, BaselineError>,
) -> Result<String, BaselineError> {
    let (replace, raise) = match outcome {
        Outcome::Reject => {
            return Ok(format!(
                "{name}: rejected. Its baseline and threshold stay. Now undo the change to the code.\n"
            ));
        }
        Outcome::NewThreshold => (false, true),
        Outcome::NewBaseline => (true, false),
        Outcome::NewBoth => (true, true),
    };
    let (old, new) = (store::read_if_any(&files.baseline)?, render()?);
    let shown = std::fs::read(&files.shown).ok();
    if shown != Some(review::record(old.as_ref(), &new)) {
        return Err(BaselineError::NotShown);
    }
    let list = std::fs::read_to_string(&files.thresholds)?;
    let threshold = threshold_in(&list, name)?;
    let comparison = match &old {
        Some(old) if old.same_shape(&new) => Some(Comparison {
            name,
            difference: Difference::between(old, &new)?,
            threshold,
            // There is none on the only system that settles changes.
            allowance: 0.0,
        }),
        _ => None,
    };
    if comparison.as_ref().is_some_and(|it| !it.is_flagged()) {
        return Err(BaselineError::NotFlagged);
    }
    let accepted = comparison.as_ref().map(|it| it.difference.value);
    let raised = match accepted.filter(|value| value.is_finite()) {
        Some(value) if raise => Some(value),
        None if raise => return Err(BaselineError::NoDifference),
        _ => None,
    };
    // An output that would be flagged even against itself cannot be a baseline.
    if replace && Difference::between(&new, &new)?.value != 0.0 {
        return Err(BaselineError::NotComparable);
    }

    let list = raised.map(|value| with_threshold(&list, name, value));
    if replace {
        std::fs::write(&files.baseline, store::write(&new))?;
    }
    if let Some(list) = list {
        std::fs::write(&files.thresholds, list)?;
    }

    let baseline = match (replace, &old) {
        (false, _) => "the baseline stays",
        (true, Some(_)) => "new baseline",
        (true, None) => "first baseline",
    };
    let threshold = if threshold == 0.0 {
        "0".to_owned()
    } else {
        format!("{threshold:e}")
    };
    let threshold = match raised {
        Some(value) => format!("threshold raised from {threshold} to {value:e}"),
        None => format!("threshold stays {threshold}"),
    };
    let numbers = comparison.map_or("there was nothing to compare with".to_owned(), |it| {
        let [lightness, a, b] = it.difference.ms_ssim;
        format!(
            "difference {:e}, MS-SSIM L {lightness:.9} a {a:.9} b {b:.9}, PSNR {:.1} dB",
            it.difference.value, it.difference.psnr
        )
    });
    Ok(format!(
        "Changed. Put this line in the pull request's description, with the name of the person who decided:\n\
         - `{name}`: {baseline}, {threshold}. Decided by <person>. ({numbers})\n"
    ))
}

/// The list with another threshold for this name, and every other line as it was.
fn with_threshold(list: &str, name: &str, threshold: f64) -> String {
    let lines = list.lines().map(|line| match line.split_once(' ') {
        // Written with every digit needed to read the same number back.
        Some((listed, _)) if listed == name => format!("{name} {threshold:e}\n"),
        _ => format!("{line}\n"),
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::image::Image;
    use test_files::folder::TemporaryFolder;

    use super::*;
    use crate::scenes::random;

    const LIST: &str = "# A comment.\nname-1 0\nname 1e-12\nother 2e-9\n";

    /// A textured output of 176 x 176 pixels, with lightness multiplied by `gain`.
    fn output(gain: f32) -> Result<Output, Box<dyn Error>> {
        let pixel = |at: usize| [gain * (0.4 + 0.2 * random(at / 176, at % 176, 0)), 0.0, 0.0];
        let pixels = (0..176 * 176).map(pixel).collect();
        Ok(Output::from_oklab(
            &Image::new(176, pixels).ok_or("no image")?,
        ))
    }

    /// A folder with a list, a baseline if there is one, and the record that `new` was shown.
    fn files(
        old: Option<&Output>,
        new: &Output,
    ) -> Result<(TemporaryFolder, Files), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let files = Files {
            baseline: folder.path().join("name.baseline"),
            thresholds: folder.path().join("thresholds.txt"),
            shown: review::record_path(folder.path(), "name"),
        };
        if let Some(old) = old {
            std::fs::write(&files.baseline, store::write(old))?;
        }
        std::fs::write(&files.thresholds, LIST)?;
        review::show(folder.path(), "name", old, new)?;
        Ok((folder, files))
    }

    #[test]
    fn test_settle_in_changes_what_each_outcome_says() -> Result<(), Box<dyn Error>> {
        let (old, new) = (output(1.0)?, output(1.01)?);
        let accepted = Difference::between(&old, &new)?.value;
        for (word, replaced, raised) in [
            ("reject", false, false),
            ("new-threshold", false, true),
            ("new-baseline", true, false),
            ("new-both", true, true),
        ] {
            let (_folder, files) = files(Some(&old), &new)?;
            let outcome = Outcome::from_word(word).ok_or("no outcome")?;
            let text = settle_in(&files, "name", outcome, || Ok(new.clone()))?;

            let expected = if replaced { &new } else { &old };
            let baseline = std::fs::read(&files.baseline)?;
            assert!(baseline == store::write(expected), "{word}");
            let list = std::fs::read_to_string(&files.thresholds)?;
            if raised {
                // Exactly the accepted difference, and no other line has changed.
                assert_eq!(threshold_in(&list, "name")?, accepted);
                assert_eq!(
                    list,
                    LIST.replace("name 1e-12", &format!("name {accepted:e}"))
                );
                assert!(text.contains(&format!("to {accepted:e}")), "{text}");
            } else {
                assert_eq!(list, LIST, "{word}");
            }
            assert_eq!(text.contains("new baseline"), replaced, "{text}");
        }
        Ok(())
    }

    #[test]
    fn test_settle_in_changes_nothing_after_an_error() -> Result<(), Box<dyn Error>> {
        use BaselineError::{NoDifference, NotComparable, NotFlagged, NotShown};
        use Outcome::{NewBaseline, NewBoth, NewThreshold};

        let (old, new, other) = (output(1.0)?, output(1.01)?, output(1.02)?);
        // Averages of opposite signs give a difference that is not a number.
        let negative = output(-9.0)?;
        let not_numbers = output(f32::NAN)?;
        type Check = fn(&BaselineError) -> bool;
        let cases: [(Outcome, &Output, &Output, Check); 7] = [
            (NewBoth, &new, &other, |error| matches!(error, NotShown)),
            (NewBaseline, &old, &old, |error| matches!(error, NotFlagged)),
            (NewThreshold, &old, &old, |error| {
                matches!(error, NotFlagged)
            }),
            (NewThreshold, &negative, &negative, |error| {
                matches!(error, NoDifference)
            }),
            (NewBoth, &negative, &negative, |error| {
                matches!(error, NoDifference)
            }),
            (NewBaseline, &not_numbers, &not_numbers, |error| {
                matches!(error, NotComparable)
            }),
            (NewThreshold, &not_numbers, &not_numbers, |error| {
                matches!(error, NoDifference)
            }),
        ];
        for (outcome, shown, now, is_expected) in cases {
            let (_folder, files) = files(Some(&old), shown)?;
            let result = settle_in(&files, "name", outcome, || Ok(now.clone()));
            let Err(error) = result else {
                return Err(format!("{outcome:?} was accepted").into());
            };
            assert!(is_expected(&error), "{outcome:?}: {error}");
            assert!(std::fs::read(&files.baseline)? == store::write(&old));
            assert_eq!(std::fs::read_to_string(&files.thresholds)?, LIST);
        }
        Ok(())
    }

    #[test]
    fn test_settle_in_needs_a_review_first() -> Result<(), Box<dyn Error>> {
        let (old, new) = (output(1.0)?, output(1.01)?);
        let (_folder, files) = files(Some(&old), &new)?;
        std::fs::remove_file(&files.shown)?;
        let result = settle_in(&files, "name", Outcome::NewBaseline, || Ok(new));
        assert!(matches!(result, Err(BaselineError::NotShown)));
        Ok(())
    }

    #[test]
    fn test_settle_in_adds_a_first_baseline() -> Result<(), Box<dyn Error>> {
        let new = output(1.0)?;
        let (_folder, files) = files(None, &new)?;
        let raised = settle_in(&files, "name", Outcome::NewThreshold, || Ok(new.clone()));
        assert!(matches!(raised, Err(BaselineError::NoDifference)));
        assert!(!files.baseline.exists());
        settle_in(&files, "name", Outcome::NewBaseline, || Ok(new.clone()))?;
        assert!(std::fs::read(&files.baseline)? == store::write(&new));
        Ok(())
    }

    #[test]
    fn test_from_word_has_no_default() {
        for word in ["", "accept", "yes", "all", "--new-both", "New-Both"] {
            assert_eq!(Outcome::from_word(word), None, "{word}");
        }
    }

    #[test]
    fn test_settle_rejects_unknown_names() {
        let result = settle("exposure-1", Outcome::Reject);
        assert!(matches!(result, Err(BaselineError::UnknownName(_))));
    }
}
