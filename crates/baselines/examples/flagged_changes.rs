//! Shows flagged changes and writes down what a person decided on one. `cargo xtask review-baselines` and
//! `cargo xtask settle-baseline <name> <outcome>` run this, since `xtask` may not depend on this crate.

use std::process::ExitCode;

use baselines::BaselineError;
use baselines::review::review;
use baselines::settle::{Outcome, settle};

const USAGE: &str = "\
Usage: cargo xtask review-baselines
       cargo xtask settle-baseline <name> <outcome>

<outcome> is what a person chose for this baseline, and has no default:
  reject         change neither; undo the change to the code yourself
  new-threshold  raise the threshold to the accepted difference
  new-baseline   replace the baseline and keep the threshold
  new-both       replace the baseline and raise the threshold to the accepted difference
";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[&str]) -> Result<ExitCode, BaselineError> {
    match arguments {
        ["review"] => {
            let review = review()?;
            print!("{}", review.text);
            // So that an agent or a script cannot take a flagged change for a pass.
            return Ok(if review.flagged == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        // One baseline at a time, so that each is named with its own outcome.
        ["settle", name, outcome] => {
            if let Some(outcome) = Outcome::from_word(outcome) {
                print!("{}", settle(name, outcome)?);
                return Ok(ExitCode::SUCCESS);
            }
        }
        _ => {}
    }
    eprint!("{USAGE}");
    Ok(ExitCode::FAILURE)
}
