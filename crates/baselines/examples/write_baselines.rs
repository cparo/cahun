//! Makes what the code renders now the baseline, for each name given:
//! `cargo run -p baselines --example write_baselines -- <name>...`
//!
//! No baseline may be added or replaced without a person's approval
//! (`docs/architecture/baselines.md` "Limits on the comparison").

use baselines::BaselineError;
use baselines::case::Case;

fn main() -> Result<(), BaselineError> {
    for name in std::env::args().skip(1) {
        let case = Case::named(&name)?;
        case.write_baseline()?;
        let size = std::fs::metadata(case.path())?.len();
        println!("{name}: {size} bytes");
    }
    Ok(())
}
