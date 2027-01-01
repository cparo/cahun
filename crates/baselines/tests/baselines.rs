//! Compares everything Cahun renders with its approved baselines.
//!
//! When this fails, a person must decide on each flagged change
//! (`docs/architecture/baselines.md` "Flagged changes").

use std::error::Error;
use std::io::Write;

use baselines::case::compare_all;
use baselines::comparison::is_reference_system;

#[test]
fn test_compare_all_flags_nothing() -> Result<(), Box<dyn Error>> {
    let (mut report, mut failed, mut largest) = (String::new(), Vec::new(), 0.0_f64);
    for (name, result) in compare_all() {
        let (line, flagged) = match result {
            Ok(comparison) => {
                largest = largest.max(comparison.difference.value);
                (comparison.to_string(), comparison.is_flagged())
            }
            Err(error) => (format!("{name:<32} FLAGGED: {error}"), true),
        };
        report += &format!("baseline: {line}\n");
        if flagged {
            failed.push(line);
        }
    }
    let system = (std::env::consts::OS, std::env::consts::ARCH);
    report += &format!(
        "baseline: largest difference on {} {}: {largest:e}\n",
        system.0, system.1
    );
    // Where the allowance applies, the numbers it is measured from must be in the log of a passing run too. The
    // test runner hides only what the print macros write, so this writes directly.
    if !is_reference_system() || !failed.is_empty() {
        std::io::stderr().write_all(format!("\n{report}").as_bytes())?;
    }
    assert!(
        failed.is_empty(),
        "{} flagged. Run `cargo xtask review-baselines`, then stop: a person must decide on each:\n{}",
        failed.len(),
        failed.join("\n")
    );
    Ok(())
}
