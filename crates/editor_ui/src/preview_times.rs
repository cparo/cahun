//! Measures how soon the preview follows each control, for the benchmark that `docs/architecture/constraints.md`
//! names for "Stay responsive".
//!
//! It goes the same way as the window, through [`Previews`] and a thread for each job, from a new setting to the
//! picture that the graphics processor gets. What the window adds is left out: passing on the movement and the
//! result, which each can wait for a frame being drawn, and sending the picture to the graphics processor.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use editor_core::EditError;
use editor_core::develop::WhiteBalanceSetting;
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::hot_pixels::HotPixelFix;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::preview::{KeptImages, KeptStage};
use editor_core::sensor::SensorValues;
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::state::{State, Step};
use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};
use editor_core::white_balance::ChosenLight;
use editor_core::workers::Workers;

use crate::error::MeasureError;
use crate::picture::Picture;
use crate::previews::{Job, Previews, Size, View, Wanted};
use crate::rendering::{ExactWork, Look, QuickWork};
use crate::zoom::{Level, Zoom};

/// How long the previews took that follow one setting.
#[derive(Debug, Clone)]
pub struct PreviewTimes {
    /// What the setting is called.
    pub setting: &'static str,
    /// The quick preview of the first movement, for which nothing is kept yet. `None` for a switch, which does not
    /// move.
    pub first: Option<Duration>,
    /// Those of the movements after it.
    pub quick: Vec<Duration>,
    /// Those with half the width and height.
    pub half: Vec<Duration>,
    /// The exact previews.
    pub exact: Vec<Duration>,
}

/// A setting, as the step that it belongs to and what its control does at a place from 0 to 1.
struct Setting {
    name: &'static str,
    step: Step,
    moves: bool,
    set: fn(&mut Look, f32) -> Result<(), EditError>,
}

const EXPOSURE: Step = Step::Edit(0);
const CURVE: Step = Step::Edit(1);
const SHARPENING: Step = Step::Edit(2);

/// Every setting that changes how a photo looks.
const SETTINGS: [Setting; 11] = [
    Setting {
        name: "Exposure",
        step: EXPOSURE,
        moves: true,
        set: |look, at| {
            let exposure = Exposure::new(1, 2.0 * at - 1.0)?;
            look.chain.edits[0].kind = EditKind::Exposure(exposure);
            Ok(())
        },
    },
    Setting {
        name: "Tone curve: a point",
        step: CURVE,
        moves: true,
        set: |look, at| set_curve(look, at, 1.0),
    },
    Setting {
        name: "Tone curve: chroma",
        step: CURVE,
        moves: true,
        set: |look, at| set_curve(look, 0.5, at),
    },
    Setting {
        name: "Sharpening: amount",
        step: SHARPENING,
        moves: true,
        set: |look, at| sharpen(look, |settings| settings.amount = 1.0 + at),
    },
    Setting {
        name: "Sharpening: detail size",
        step: SHARPENING,
        moves: true,
        set: |look, at| sharpen(look, |settings| settings.detail_size = 3.0 * at),
    },
    Setting {
        name: "Sharpening: noise threshold",
        step: SHARPENING,
        moves: true,
        set: |look, at| sharpen(look, |settings| settings.noise_threshold = 8.0 * at),
    },
    Setting {
        name: "Sharpening: detail limit",
        step: SHARPENING,
        moves: true,
        set: |look, at| sharpen(look, |settings| settings.detail_limit = 1.0 + 19.0 * at),
    },
    Setting {
        name: "White balance: temperature",
        step: Step::SensorStage,
        moves: true,
        set: |look, at| set_light(look, 3000.0 + 6000.0 * at, 0.0),
    },
    Setting {
        name: "White balance: tint",
        step: Step::SensorStage,
        moves: true,
        set: |look, at| set_light(look, 5500.0, 100.0 * at - 50.0),
    },
    Setting {
        name: "Noise reduction: amount",
        step: Step::SensorStage,
        moves: true,
        set: |look, at| {
            look.sensor_stage.noise_reduction = NoiseReduction::new(1, 0.2 + 0.8 * at)?;
            Ok(())
        },
    },
    Setting {
        name: "Fix hot pixels (a switch)",
        step: Step::SensorStage,
        moves: false,
        set: |look, at| {
            look.sensor_stage.hot_pixel_fix = HotPixelFix::new(1, at > 0.5)?;
            Ok(())
        },
    },
];

/// A curve with this chroma setting and a point in the middle that moves up and down.
fn set_curve(look: &mut Look, at: f32, chroma: f32) -> Result<(), EditError> {
    let point = |left, at: [f32; 2], right| {
        let position = |[input, output]: [f32; 2]| Position::new(input, output);
        CurvePoint {
            at: position(at),
            left: Option::map(left, position),
            right: Option::map(right, position),
            split: false,
        }
    };
    let middle = (100.0 * (at - 0.5)).round() / 100.0 - 4.0;
    let points = vec![
        point(None, [-12.0, -12.0], Some([-10.0, -11.0])),
        point(
            Some([-5.0, middle - 1.0]),
            [-4.0, middle],
            Some([-3.0, middle + 1.0]),
        ),
        point(Some([2.0, 2.0]), [4.0, 3.0], None),
    ];
    look.chain.edits[1].kind = EditKind::ToneCurve(ToneCurve::new(1, points, false, chroma)?);
    Ok(())
}

fn sharpen(look: &mut Look, set: impl Fn(&mut SharpeningSettings)) -> Result<(), EditError> {
    let mut settings = SharpeningSettings::default();
    set(&mut settings);
    look.chain.edits[2].kind = EditKind::Sharpening(Sharpening::new(1, settings)?);
    Ok(())
}

fn set_light(look: &mut Look, temperature: f32, tint: f32) -> Result<(), EditError> {
    let light = ChosenLight::new(temperature, tint)?;
    look.sensor_stage.white_balance = WhiteBalanceSetting::Light(light);
    Ok(())
}

/// Measures the previews of a photo that has the starting chain and sharpening, for a photo area of this width and
/// height in physical pixels, which shows the middle of the photo at this level. Each is made `runs` times. At 100% and
/// above there are none with half the width and height.
///
/// # Errors
///
/// When a setting or a preview fails.
pub fn time_previews(
    sensor: &Arc<SensorValues>,
    area: (u32, u32),
    level: Level,
    runs: usize,
) -> Result<Vec<PreviewTimes>, MeasureError> {
    let mut look = Look::from(&State::starting(sensor.calibration().highlight_room));
    let sharpening = EditKind::Sharpening(Sharpening::default());
    look.chain.edits.push(Edit::new(sharpening));
    SETTINGS
        .iter()
        .map(|setting| time_setting(setting, sensor, &look, (area, level), runs))
        .collect()
}

fn time_setting(
    setting: &Setting,
    sensor: &Arc<SensorValues>,
    look: &Look,
    (area, level): (Size, Level),
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    // Each movement goes to a place where the control was not yet.
    let places = 3 * runs + 2;
    let mut looks = (0..places).map(|step| {
        let mut look = look.clone();
        // A switch has only two.
        let place = if setting.moves {
            step as f32 / places as f32
        } else {
            (step % 2) as f32
        };
        (setting.set)(&mut look, place).map(|()| look)
    });
    let mut next = || {
        looks
            .next()
            .ok_or(MeasureError::NoPreview)?
            .map_err(MeasureError::from)
    };
    let mut window = Measured::open(sensor, next()?, setting.step, (area, level))?;
    let mut first = None;
    let (mut quick, mut half) = (Vec::new(), Vec::new());
    if setting.moves {
        first = Some(window.quick(next()?, false)?);
        for _ in 0..runs {
            quick.push(window.quick(next()?, false)?);
        }
        if !level.is_full_size() {
            window.quick(next()?, true)?;
            for _ in 0..runs.saturating_sub(1) {
                half.push(window.quick(next()?, true)?);
            }
        }
    }
    let exact = (0..runs)
        .map(|_| window.exact(next()?))
        .collect::<Result<_, _>>()?;
    Ok(PreviewTimes {
        setting: setting.name,
        first,
        quick,
        half,
        exact,
    })
}

/// A photo that is open as in the window, but without one.
struct Measured {
    sensor: Arc<SensorValues>,
    stage: Arc<KeptStage>,
    kept: KeptImages,
    previews: Previews<Look, Arc<Picture>>,
    selected: Step,
    view: View,
    is_full_size: bool,
}

impl Measured {
    fn open(
        sensor: &Arc<SensorValues>,
        look: Look,
        selected: Step,
        (area, level): (Size, Level),
    ) -> Result<Self, MeasureError> {
        let work = ExactWork {
            sensor: Arc::clone(sensor),
            stage: None,
            look,
            size: None,
        };
        let finished = work.run(&Workers::all())?;
        let full = (
            finished.image.width() as u32,
            finished.image.height() as u32,
        );
        let mut zoom = Zoom::default();
        zoom.zoom_to(level, full, area);
        Ok(Self {
            sensor: Arc::clone(sensor),
            stage: finished.stage,
            kept: KeptImages::default(),
            previews: Previews::new(finished.look),
            selected,
            view: zoom.view(full, area).ok_or(MeasureError::NoPreview)?,
            is_full_size: level.is_full_size(),
        })
    }

    /// The jobs for this look.
    fn next(&mut self, look: &Look, is_moving: bool) -> Vec<Job> {
        let wanted = Wanted {
            edits: look.clone(),
            is_moving,
            is_costly: !self.stage.suits(&look.sensor_stage),
            view: Some(self.view),
            is_full_size: self.is_full_size,
        };
        self.previews.next(wanted, Instant::now())
    }

    /// How long it takes from a movement to its quick preview.
    fn quick(&mut self, look: Look, is_half: bool) -> Result<Duration, MeasureError> {
        let start = Instant::now();
        let jobs = self.next(&look, true);
        let job = jobs.into_iter().find_map(|job| match job {
            Job::Quick(ticket, view, _) => Some((ticket, view)),
            _ => None,
        });
        let (ticket, view) = job.ok_or(MeasureError::NoPreview)?;
        let work = QuickWork {
            sensor: Arc::clone(&self.sensor),
            stage: Arc::clone(&self.stage),
            kept: std::mem::take(&mut self.kept),
            look,
            selected: self.selected,
            view,
            is_half,
            room: 1_000_000_000,
        };
        let done = on_thread(move || work.run(&Workers::all()))??;
        self.kept = done.kept;
        let picture = Some(done.picture);
        if !self.previews.quick_ended(ticket, picture, Instant::now()) {
            return Err(MeasureError::NoPreview);
        }
        let time = start.elapsed();
        // In the window this is kept, so that going back is fast. Here each movement is to do all of its work.
        if self.stage.suits(done.stage.settings()) {
            self.stage = done.stage;
        }
        Ok(time)
    }

    /// How long it takes from letting go to the exact preview.
    fn exact(&mut self, look: Look) -> Result<Duration, MeasureError> {
        let start = Instant::now();
        let jobs = self.next(&look, false);
        let job = jobs.into_iter().find_map(|job| match job {
            Job::Exact(ticket, size, switch) => Some((ticket, size, switch)),
            _ => None,
        });
        let (ticket, size, switch) = job.ok_or(MeasureError::NoPreview)?;
        let work = ExactWork {
            sensor: Arc::clone(&self.sensor),
            stage: Some(Arc::clone(&self.stage)),
            look,
            size,
        };
        let workers = Workers::all().abandoned_by(&switch);
        let finished = on_thread(move || work.run(&workers))??;
        if !self.previews.exact_ended(ticket, Ok(finished.picture)) {
            return Err(MeasureError::NoPreview);
        }
        let time = start.elapsed();
        self.stage = finished.stage;
        Ok(time)
    }
}

/// Runs this on a new thread, as the window does.
fn on_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, MeasureError> {
    let thread = thread::Builder::new().spawn(work);
    let thread = thread.map_err(|_| MeasureError::NoPreview)?;
    thread.join().map_err(|_| MeasureError::NoPreview)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::state::tests::sensor;

    #[test]
    fn test_time_previews_covers_every_setting() -> Result<(), Box<dyn Error>> {
        for (level, halves) in [(Level::Fit, 1), (Level::Full, 0)] {
            let times = time_previews(&sensor()?, (6, 6), level, 2)?;
            assert_eq!(times.len(), SETTINGS.len());
            for times in times {
                let is_switch = times.setting.contains("switch");
                let (quick, half) = if is_switch { (0, 0) } else { (2, halves) };
                assert_eq!(times.first.is_none(), is_switch);
                assert_eq!(times.quick.len(), quick, "{}", times.setting);
                assert_eq!(times.half.len(), half, "{}", times.setting);
                assert_eq!(times.exact.len(), 2, "{}", times.setting);
            }
        }
        Ok(())
    }
}
