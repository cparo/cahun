//! What each baseline covers, and the run that compares them all.
//!
//! Patent conditions (ADR-0103): a case compares what Cahun's own code calculates. It must not be a video, a
//! screenshot or the output of a graphics processor.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use editor_core::compose::{Compose, Guide, Placed, Ratio};
use editor_core::develop::{Demosaicing, SensorStage, WhiteBalanceSetting, develop};
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::exposure::Exposure;
use editor_core::frame::Framed;
use editor_core::hot_pixels::HotPixelFix;
use editor_core::image::{Image, Oklab};
use editor_core::noise_reduction::NoiseReduction;
use editor_core::sensor::{AspectRatio, SensorValues};
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};
use editor_core::white_balance::ChosenLight;
use editor_core::workers::Workers;

use crate::comparison::{Comparison, Difference, allowance};
use crate::error::BaselineError;
use crate::output::Output;
use crate::{scenes, sensor_scenes, store};

/// The difference threshold of every baseline, each on a line of its own after its name.
///
/// Patent condition (ADR-0103): a person raises a threshold by hand. None may be learned from people's
/// judgments.
const THRESHOLDS: &str = include_str!("../thresholds.txt");

/// Where that list is.
pub(crate) const THRESHOLDS_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/thresholds.txt");

/// A test image, what is done to it, and the name of the baseline that holds the approved result.
#[derive(Debug, Clone, Copy)]
pub struct Case {
    /// The baseline's name: the edit or step with its version, or `whole-path`, and then what the image shows.
    pub name: &'static str,
    render: fn() -> Result<Output, BaselineError>,
}

/// Every case.
pub const CASES: &[Case] = &[
    Case {
        name: "exposure-1-smooth-gray",
        render: || edit(scenes::smooth_gray()?, exposure(1.3)?),
    },
    Case {
        name: "exposure-1-strong-colors",
        render: || edit(scenes::strong_colors()?, exposure(-0.7)?),
    },
    Case {
        name: "tone-curve-1-smooth-gray",
        render: || edit(scenes::smooth_gray()?, soft_shoulder()?),
    },
    Case {
        name: "tone-curve-1-strong-colors",
        render: || edit(scenes::strong_colors()?, falling_curve()?),
    },
    Case {
        name: "sharpening-1-smooth-gray",
        render: || {
            let sharpening = sharpening(6.0, 2.0, 0.0, 20.0)?;
            edit(scenes::smooth_gray()?, sharpening)
        },
    },
    Case {
        name: "sharpening-1-hard-edges",
        render: || edit(scenes::hard_edges()?, usual_sharpening()?),
    },
    Case {
        name: "sharpening-1-fine-texture",
        render: || edit(scenes::fine_texture()?, sharpening(3.0, 1.0, 2.0, 5.0)?),
    },
    Case {
        name: "compose-1-smooth-gray",
        render: || {
            // As set in a camera on its side. The gray changes from left to right, where this leaves out columns.
            let portrait = AspectRatio {
                width: 3,
                height: 4,
            };
            cropped_edit(
                scenes::smooth_gray()?,
                portrait,
                EditKind::Compose(as_shot()?),
            )
        },
    },
    Case {
        name: "compose-1-smooth-gray-turned-a-little",
        render: || edit(scenes::smooth_gray()?, turned(-3.0, [240.0, 200.0])?),
    },
    Case {
        name: "compose-1-smooth-gray-turned-far",
        render: || edit(scenes::smooth_gray()?, turned(60.0, [180.0, 180.0])?),
    },
    Case {
        name: "compose-1-fine-texture-turned-a-little",
        render: || edit(scenes::fine_texture()?, turned(3.0, [240.0, 200.0])?),
    },
    Case {
        name: "compose-1-fine-texture-turned-far",
        render: || edit(scenes::fine_texture()?, turned(-120.0, [180.0, 180.0])?),
    },
    Case {
        name: "hot-pixel-fix-1-hot-pixels",
        render: || sensor_stage(&sensor_scenes::hot_pixels()?, &only_hot_pixel_fix()?),
    },
    Case {
        name: "noise-reduction-1-detail",
        render: || sensor_stage(&sensor_scenes::noisy_detail()?, &only_noise_reduction()?),
    },
    Case {
        name: "markesteijn-1-smooth-gray",
        render: || sensor_stage(&sensor_scenes::smooth_gray()?, &markesteijn_1()?),
    },
    Case {
        name: "markesteijn-1-fine-lines",
        render: || sensor_stage(&sensor_scenes::fine_lines_x_trans()?, &markesteijn_1()?),
    },
    Case {
        name: "markesteijn-1-colored-edges",
        render: || sensor_stage(&sensor_scenes::colored_edges()?, &markesteijn_1()?),
    },
    Case {
        name: "average-1-fine-lines",
        render: || sensor_stage(&sensor_scenes::fine_lines_bayer()?, &only_demosaicing()?),
    },
    Case {
        name: "whole-path-smooth-gray",
        render: || {
            let sensor = sensor_scenes::smooth_gray()?;
            export(&sensor, &only_demosaicing()?, &[usual_sharpening()?])
        },
    },
    Case {
        name: "whole-path-blown-highlight",
        render: || {
            let sensor = sensor_scenes::blown_highlight()?;
            export(&sensor, &only_demosaicing()?, &[])
        },
    },
    Case {
        name: "whole-path-every-step",
        render: || {
            let stage = SensorStage {
                noise_reduction: NoiseReduction::new(1, 0.5)?,
                white_balance: WhiteBalanceSetting::Light(ChosenLight::new(6000.0, -10.0)?),
                ..only_hot_pixel_fix()?
            };
            let edits = [exposure(0.5)?, usual_sharpening()?];
            export(&sensor_scenes::clear_hot_pixels()?, &stage, &edits)
        },
    },
];

/// The direct output of one edit, of a photo that was not cropped in the camera.
fn edit(image: Image<Oklab>, kind: EditKind) -> Result<Output, BaselineError> {
    // The test images are square.
    let square = AspectRatio {
        width: 1,
        height: 1,
    };
    cropped_edit(image, square, kind)
}

/// The direct output of one edit, of a photo with this ratio set in the camera.
fn cropped_edit(
    image: Image<Oklab>,
    ratio: AspectRatio,
    kind: EditKind,
) -> Result<Output, BaselineError> {
    let chain = EditChain {
        edits: vec![Edit::new(kind)],
    };
    let workers = Workers::all();
    Ok(Output::from_oklab(
        &chain
            .apply(Framed::new(image, ratio), &workers)?
            .cut(&workers)?,
    ))
}

/// Version 1 of exposure.
fn exposure(stops: f32) -> Result<EditKind, BaselineError> {
    Ok(EditKind::Exposure(Exposure::new(1, stops)?))
}

/// Version 1 of compose, with the frame that was set in the camera.
fn as_shot() -> Result<Compose, BaselineError> {
    Ok(Compose::new(1, Ratio::AsShot, Guide::None)?)
}

/// Version 1 of compose, turning by this angle, with a frame of this size in the middle of a test image.
fn turned(angle: f32, size: [f64; 2]) -> Result<EditKind, BaselineError> {
    let middle = scenes::SIDE as f64 / 2.0;
    let placed = Placed::new([middle, middle], size)?;
    let compose = as_shot()?.with_angle(angle)?.with_placed(Some(placed));
    Ok(EditKind::Compose(compose))
}

/// Version 1 of sharpening.
fn sharpening(
    amount: f32,
    detail_size: f32,
    noise_threshold: f32,
    detail_limit: f32,
) -> Result<EditKind, BaselineError> {
    let settings = SharpeningSettings {
        amount,
        detail_size,
        noise_threshold,
        detail_limit,
    };
    Ok(EditKind::Sharpening(Sharpening::new(1, settings)?))
}

/// Version 1 of sharpening with its first defaults, written out so that new ones change no baseline.
fn usual_sharpening() -> Result<EditKind, BaselineError> {
    sharpening(1.75, 0.5, 2.0, 8.0)
}

/// Version 1 of the tone curve, with the soft shoulder that photos with much highlight room open with. Its
/// numbers are written out, so that a new starting curve changes no baseline of the edit.
fn soft_shoulder() -> Result<EditKind, BaselineError> {
    let at = Position::new;
    let point = |left, place, right| CurvePoint {
        at: place,
        left,
        right,
        split: false,
    };
    let points = vec![
        point(None, at(-12.0, -12.0), Some(at(-8.2, -12.0))),
        point(
            Some(at(-7.33, -12.0)),
            at(-4.45, -5.43),
            Some(at(-2.55, -1.1)),
        ),
        point(Some(at(-0.28, 0.0)), at(1.72, 0.0), Some(at(2.72, 0.0))),
        point(Some(at(3.0, 0.0)), at(4.0, 0.0), None),
    ];
    Ok(EditKind::ToneCurve(ToneCurve::new(1, points, false, 1.0)?))
}

/// Version 1 of the tone curve, lifting the shadows, steep in the middle and falling above white, with half the
/// change in chroma.
fn falling_curve() -> Result<EditKind, BaselineError> {
    let at = Position::new;
    let point = |left, place, right| CurvePoint {
        at: place,
        left,
        right,
        split: true,
    };
    let points = vec![
        point(None, at(-12.0, -9.0), Some(at(-9.0, -9.0))),
        point(Some(at(-5.0, -6.0)), at(-3.0, -4.0), Some(at(-2.0, -2.0))),
        point(Some(at(-1.0, 0.0)), at(0.5, 0.0), Some(at(1.5, 0.0))),
        point(Some(at(3.0, -1.5)), at(4.0, -2.0), None),
    ];
    Ok(EditKind::ToneCurve(ToneCurve::new(1, points, true, 0.5)?))
}

/// Settings that leave out every step that can be left out.
fn only_demosaicing() -> Result<SensorStage, BaselineError> {
    Ok(SensorStage {
        hot_pixel_fix: HotPixelFix::new(1, false)?,
        noise_reduction: NoiseReduction::new(1, 0.0)?,
        ..SensorStage::default()
    })
}

/// [`only_demosaicing`] with version 1 of Markesteijn's algorithm.
fn markesteijn_1() -> Result<SensorStage, BaselineError> {
    Ok(SensorStage {
        demosaicing: Some(Demosaicing::Markesteijn1),
        ..only_demosaicing()?
    })
}

/// [`only_demosaicing`] and version 1 of the hot pixel fix.
fn only_hot_pixel_fix() -> Result<SensorStage, BaselineError> {
    Ok(SensorStage {
        hot_pixel_fix: HotPixelFix::new(1, true)?,
        ..only_demosaicing()?
    })
}

/// [`only_demosaicing`] and version 1 of noise reduction.
fn only_noise_reduction() -> Result<SensorStage, BaselineError> {
    Ok(SensorStage {
        noise_reduction: NoiseReduction::new(1, 0.7)?,
        ..only_demosaicing()?
    })
}

/// The sensor stage's image. It is an error if a step was left out.
fn developed(sensor: &SensorValues, stage: &SensorStage) -> Result<Framed, BaselineError> {
    let developed = develop(sensor, stage, &Workers::all())?;
    match developed.warnings.first() {
        Some(warning) => Err(BaselineError::Warning(warning.to_string())),
        None => Ok(developed.image),
    }
}

/// The output of the sensor stage.
fn sensor_stage(sensor: &SensorValues, stage: &SensorStage) -> Result<Output, BaselineError> {
    Ok(Output::from_oklab(developed(sensor, stage)?.image()))
}

/// The exported image of these sensor values, with the chain that a photo opens with and then `edits`.
fn export(
    sensor: &SensorValues,
    stage: &SensorStage,
    edits: &[EditKind],
) -> Result<Output, BaselineError> {
    let mut chain = EditChain::starting(sensor.calibration().highlight_room);
    chain.edits.extend(edits.iter().cloned().map(Edit::new));
    let workers = Workers::all();
    let edited = chain.apply(developed(sensor, stage)?, &workers)?;
    Output::from_export(edited.cut(&workers)?)
}

impl Case {
    /// The case whose baseline has this name.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn named(name: &str) -> Result<&'static Self, BaselineError> {
        let found = CASES.iter().find(|case| case.name == name);
        found.ok_or_else(|| BaselineError::UnknownName(name.to_owned()))
    }

    /// Renders the new output.
    ///
    /// # Errors
    ///
    /// When the test image or a setting cannot be used.
    pub fn render(&self) -> Result<Output, BaselineError> {
        (self.render)()
    }

    /// Where the baseline's file is.
    pub fn path(&self) -> PathBuf {
        let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("approved");
        folder.join(format!("{}.baseline", self.name))
    }

    /// Reads the approved output.
    ///
    /// # Errors
    ///
    /// When the file is missing or damaged.
    pub fn baseline(&self) -> Result<Output, BaselineError> {
        store::read(&std::fs::read(self.path())?).ok_or(BaselineError::Damaged)
    }

    /// The baseline's own difference threshold.
    ///
    /// # Errors
    ///
    /// When the list has none for it, or not a number from 0.
    pub fn threshold(&self) -> Result<f64, BaselineError> {
        threshold_in(THRESHOLDS, self.name)
    }

    /// Renders the new output and compares it with the baseline.
    ///
    /// # Errors
    ///
    /// When either cannot be had, or they cannot be compared.
    pub fn compare(&self) -> Result<Comparison, BaselineError> {
        Ok(Comparison {
            name: self.name,
            difference: Difference::between(&self.baseline()?, &self.render()?)?,
            threshold: self.threshold()?,
            allowance: allowance(),
        })
    }
}

/// The names and numbers of a list of thresholds.
fn threshold_lines(list: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = list
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty());
    lines.map(|line| line.split_once(' ').unwrap_or((line, "")))
}

/// The threshold that this list has for a name.
pub(crate) fn threshold_in(list: &str, name: &str) -> Result<f64, BaselineError> {
    let mut found = threshold_lines(list).filter(|(listed, _)| *listed == name);
    let (Some((_, number)), None) = (found.next(), found.next()) else {
        let message = format!("\"{name}\" must be in it once");
        return Err(BaselineError::Thresholds(message));
    };
    let number: Option<f64> = number.trim().parse().ok();
    number
        .filter(|number| number.is_finite() && *number >= 0.0)
        .ok_or_else(|| BaselineError::Thresholds(format!("\"{name}\" has no number from 0")))
}

/// What came of every case, in the order of [`CASES`].
pub type Results = Vec<(&'static str, Result<Comparison, BaselineError>)>;

/// Compares every case with its baseline, several at once.
pub fn compare_all() -> Results {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads.min(CASES.len()) {
            scope.spawn(|| {
                while let Some(case) = CASES.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = case.compare();
                    // A case that panics ends the whole run, so a poisoned lock cannot be seen after it.
                    let mut results = results.lock().unwrap_or_else(|lock| lock.into_inner());
                    results.push((case.name, result));
                }
            });
        }
    });
    let mut results = results
        .into_inner()
        .unwrap_or_else(|lock| lock.into_inner());
    let place = |name: &str| CASES.iter().position(|case| case.name == name);
    results.sort_by_key(|(name, _)| place(name));
    results
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_thresholds_has_every_case_once_and_nothing_else() -> Result<(), Box<dyn Error>> {
        let listed: Vec<&str> = threshold_lines(THRESHOLDS).map(|(name, _)| name).collect();
        let names: Vec<&str> = CASES.iter().map(|case| case.name).collect();
        assert_eq!(listed, names);
        for case in CASES {
            case.threshold()?;
        }
        Ok(())
    }

    #[test]
    fn test_threshold_in_rejects_mistakes() -> Result<(), Box<dyn Error>> {
        assert_eq!(threshold_in("# comment\n\na 1e-6\nb 0", "a")?, 1e-6);
        for list in ["", "b 0", "a", "a x", "a -1", "a NaN", "a inf", "a 0\na 0"] {
            let result = threshold_in(list, "a");
            assert!(
                matches!(result, Err(BaselineError::Thresholds(_))),
                "{list}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_cases_cover_every_version() -> Result<(), Box<dyn Error>> {
        let edits = [
            ("exposure", Exposure::VERSIONS),
            ("tone-curve", ToneCurve::VERSIONS),
            ("sharpening", Sharpening::VERSIONS),
            ("compose", Compose::VERSIONS),
            ("hot-pixel-fix", HotPixelFix::VERSIONS),
            ("noise-reduction", NoiseReduction::VERSIONS),
        ];
        for (name, versions) in edits {
            for version in versions {
                let prefix = format!("{name}-{version}-");
                let count = CASES
                    .iter()
                    .filter(|case| case.name.starts_with(&prefix))
                    .count();
                assert!(count > 0, "{prefix}");
            }
        }
        // Every version of an edit needs a smooth, near-neutral image, to catch tints.
        for (name, versions) in &edits[..4] {
            for version in *versions {
                Case::named(&format!("{name}-{version}-smooth-gray"))?;
            }
        }
        Ok(())
    }

    #[test]
    fn test_baselines_folder_holds_only_the_cases() -> Result<(), Box<dyn Error>> {
        let folder = CASES[0].path();
        let folder = folder.parent().ok_or("no folder")?;
        for file in std::fs::read_dir(folder)? {
            let path = file?.path();
            assert!(CASES.iter().any(|case| case.path() == path), "{path:?}");
        }
        Ok(())
    }

    #[test]
    fn test_a_small_change_to_an_edit_is_flagged() -> Result<(), Box<dyn Error>> {
        // What the code would give if exposure were 0.1% too strong, or sharpening 1%.
        let changed = [
            (
                "exposure-1-smooth-gray",
                edit(scenes::smooth_gray()?, exposure(1.3013)?)?,
            ),
            (
                "sharpening-1-hard-edges",
                edit(scenes::hard_edges()?, sharpening(1.7675, 0.5, 2.0, 8.0)?)?,
            ),
        ];
        for (name, output) in changed {
            let case = Case::named(name)?;
            let comparison = Comparison {
                name: case.name,
                difference: Difference::between(&case.baseline()?, &output)?,
                threshold: case.threshold()?,
                allowance: allowance(),
            };
            assert!(comparison.is_flagged(), "{comparison}");
            assert!(comparison.to_string().contains(name));
        }
        assert!(Case::named("no-such-baseline").is_err());
        Ok(())
    }
}
