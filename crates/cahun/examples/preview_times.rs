//! Measures how soon the window's preview follows each control, on a photo of your own:
//!
//! ```sh
//! cargo run --release -p cahun --example preview_times -- PHOTO.RAF [WIDTH HEIGHT]
//! ```
//!
//! The photo is only read. The width and height are those of the photo area in physical pixels, 2560 x 1600 unless
//! given. They are measured with the whole photo in view and at 100%, each without the wipe and with it. This is the benchmark for "Stay responsive" in `docs/architecture/constraints.md`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use editor_ui::{Level, PreviewTimes};

/// How often each preview is made.
const RUNS: usize = 9;

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (photo, area) = match arguments.as_slice() {
        [photo] => (photo, (2560, 1600)),
        [photo, width, height] => {
            let side = |text: &String| text.parse().with_context(|| format!("bad side: {text}"));
            (photo, (side(width)?, side(height)?))
        }
        _ => bail!("name a raw file, and if you like a width and a height"),
    };
    let sensor = raw_import::read_sensor_values(&PathBuf::from(photo))?;
    let sensor = Arc::new(sensor);
    println!("Milliseconds, minimum / median / maximum of {RUNS}, for {area:?}.");
    for (name, level) in [("fit", Level::Fit), ("100%", Level::Full)] {
        for (wipe, has_wipe) in [("hidden", false), ("shown", true)] {
            println!("\nZoom: {name}. Wipe: {wipe}.\n");
            let times = editor_ui::time_previews(&sensor, area, level, has_wipe, RUNS)?;
            print_times(times);
        }
    }
    Ok(())
}

/// Prints these times as a table.
fn print_times(times: Vec<PreviewTimes>) {
    println!("| Setting | First movement | Quick | Half size | Exact |");
    println!("|---|---|---|---|---|");
    for time in times {
        let first = time.first.map_or("-".to_owned(), |time| one(&time));
        println!(
            "| {} | {first} | {} | {} | {} |",
            time.setting,
            summary(time.quick),
            summary(time.half),
            summary(time.exact)
        );
    }
}

/// The fastest, middle and slowest of these times.
fn summary(mut times: Vec<Duration>) -> String {
    times.sort();
    let chosen = [times.first(), times.get(times.len() / 2), times.last()];
    let chosen: Vec<String> = chosen.into_iter().flatten().map(one).collect();
    if chosen.is_empty() {
        return "-".to_owned();
    }
    chosen.join(" / ")
}

fn one(time: &Duration) -> String {
    format!("{:.1}", time.as_secs_f64() * 1000.0)
}
