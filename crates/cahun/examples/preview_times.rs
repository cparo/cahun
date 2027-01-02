//! Measures how soon the window's preview follows each control, on a photo of your own:
//!
//! ```sh
//! cargo run --release -p cahun --example preview_times -- [--while-exporting] [--turned] PHOTO.RAF [WIDTH HEIGHT]
//! ```
//!
//! The photo is only read. The width and height are those of the photo area in physical pixels, 2560 x 1600 unless
//! given. They are measured with the whole photo in view and at 100%, each without the wipe and with it. With
//! `--while-exporting`, the photo is exported over and over meanwhile, as the window does it, into files in the system's
//! temporary folder that are deleted again. With `--turned`, a compose edit before sharpening turns the photo by 5 degrees,
//! and turning the full photo is measured too. This is the benchmark for "Stay responsive" in `docs/architecture/constraints.md`.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::compose::{Compose, Placed};
use editor_core::develop::{SensorStage, develop};
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::export::ExportFormat;
use editor_core::frame::Framing;
use editor_core::sensor::SensorValues;
use editor_core::sharpening::Sharpening;
use editor_core::state::State;
use editor_core::workers::{AbandonSwitch, RightOfWay, Workers};
use editor_ui::{Level, PreviewTimes};
use image_export::Existing;

/// How often each preview is made.
const RUNS: usize = 9;

/// How far `--turned` turns the photo, in degrees.
const ANGLE: f32 = 5.0;

fn main() -> Result<()> {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut has = |option: &str| {
        let count = arguments.len();
        arguments.retain(|argument| argument != option);
        arguments.len() < count
    };
    let (is_exporting, is_turned) = (has("--while-exporting"), has("--turned"));
    let angle = is_turned.then_some(ANGLE);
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
    let done = AbandonSwitch::default();
    let right = RightOfWay::default();
    let exports = is_exporting.then(|| {
        let workers = Workers::in_background(&right).abandoned_by(&done);
        let sensor = Arc::clone(&sensor);
        thread::spawn(move || export_until(&sensor, &workers))
    });
    println!("Milliseconds, minimum / median / maximum of {RUNS}, for {area:?}.");
    for (name, level) in [("fit", Level::Fit), ("100%", Level::Full)] {
        for (wipe, has_wipe) in [("hidden", false), ("shown", true)] {
            println!("\nZoom: {name}. Wipe: {wipe}.\n");
            let times =
                editor_ui::time_previews(&sensor, area, level, has_wipe, angle, RUNS, &right)?;
            print_times(times);
        }
    }
    if let Some(angle) = angle {
        let times = summary(time_turning(&sensor, angle)?);
        println!("\nMilliseconds to turn the full photo by {angle} degrees: {times}.");
    }
    done.abandon();
    if let Some(Ok(times)) = exports.map(|exports| exports.join()) {
        println!("\nMilliseconds for one export: {}.", summary(times?));
    }
    Ok(())
}

/// How long it takes to turn all of the photo by this angle, with the largest frame of its ratio, at full size.
fn time_turning(sensor: &SensorValues, angle: f32) -> Result<Vec<Duration>> {
    let workers = Workers::all();
    let photo = develop(sensor, &SensorStage::default(), &workers)?.image;
    let (width, height) = Framing::of(sensor).size();
    let (width, height) = (width as f64, height as f64);
    let placed = Placed::new([width / 2.0, height / 2.0], [width, height])?;
    let compose = Compose::default().with_angle(angle)?;
    let compose = compose.with_placed(Some(placed));
    let chain = EditChain {
        edits: vec![Edit::new(EditKind::Compose(compose))],
    };
    let mut times = Vec::new();
    for _ in 0..RUNS {
        let photo = photo.clone();
        let start = Instant::now();
        chain.apply(photo, &workers)?;
        times.push(start.elapsed());
    }
    Ok(times)
}

/// Exports the photo with the chain that it opens with and sharpening, as a JPEG and a TIFF file in turn, until that is
/// abandoned. Gives how long each took.
fn export_until(sensor: &SensorValues, workers: &Workers) -> Result<Vec<Duration>> {
    let mut state = State::opening(sensor);
    let sharpening = EditKind::Sharpening(Sharpening::default());
    state.chain.edits.push(Edit::new(sharpening));
    let path = std::env::temp_dir().join(format!("cahun-times-{}", std::process::id()));
    let mut times = Vec::new();
    for format in [ExportFormat::Jpeg, ExportFormat::Tiff].into_iter().cycle() {
        state.export.format = format;
        let start = Instant::now();
        let export = || -> Result<()> {
            let developed = develop(sensor, &state.sensor_stage, workers)?;
            let edited = state.chain.apply(developed.image, workers)?;
            let image = encode_srgb(fit_to_srgb(edited.cut(workers)?, workers)?, workers)?;
            let existing = Existing::ReplaceIf(&|| true);
            image_export::write_file(&path, &image, &state.export, existing, workers)?;
            Ok(())
        };
        let result = export();
        if workers.is_abandoned() {
            break;
        }
        result?;
        times.push(start.elapsed());
    }
    std::fs::remove_file(&path)?;
    Ok(times)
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
