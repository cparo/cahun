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
use editor_core::edit::{Edit, EditKind};
use editor_core::hot_pixels::HotPixelFix;
use editor_core::preview::{KeptImages, KeptStage};
use editor_core::sensor::SensorValues;
use editor_core::sharpening::Sharpening;
use editor_core::state::{State, Step};
use editor_core::white_balance::Light;
use editor_core::workers::Workers;

use crate::curve_changes::Side;
use crate::curve_pointer::{Hold, STOP, handle_place, place};
use crate::error::MeasureError;
use crate::numbers::{self, Number, Shown};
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

/// A setting, as the step that it belongs to and its control.
struct Setting {
    name: &'static str,
    step: Step,
    control: Control,
}

/// What the pointer holds of a tone curve.
#[derive(Clone, Copy)]
enum Part {
    Point,
    Handle,
}

/// What changes a setting.
enum Control {
    /// The slider of a number, as it is in the window.
    Slider(Number),
    /// The pointer, which drags this part of the tone curve's second point up by up to a stop.
    Curve(Part),
    /// A switch, which does not move.
    Switch(fn(&mut State, bool) -> Result<(), EditError>),
}

const EXPOSURE: Step = Step::Edit(0);
const CURVE: Step = Step::Edit(1);
const SHARPENING: Step = Step::Edit(2);

/// A setting that is a number.
const fn slider(name: &'static str, step: Step, number: Number) -> Setting {
    Setting {
        name,
        step,
        control: Control::Slider(number),
    }
}

/// Every setting that changes how a photo looks.
const SETTINGS: [Setting; 12] = [
    slider("Exposure", EXPOSURE, Number::Exposure),
    Setting {
        name: "Tone curve: a point",
        step: CURVE,
        control: Control::Curve(Part::Point),
    },
    Setting {
        name: "Tone curve: a handle",
        step: CURVE,
        control: Control::Curve(Part::Handle),
    },
    slider("Tone curve: chroma", CURVE, Number::Chroma),
    slider("Sharpening: amount", SHARPENING, Number::SharpeningAmount),
    slider("Sharpening: detail size", SHARPENING, Number::DetailSize),
    slider(
        "Sharpening: noise threshold",
        SHARPENING,
        Number::NoiseThreshold,
    ),
    slider("Sharpening: detail limit", SHARPENING, Number::DetailLimit),
    slider(
        "White balance: temperature",
        Step::SensorStage,
        Number::Temperature,
    ),
    slider("White balance: tint", Step::SensorStage, Number::Tint),
    slider(
        "Noise reduction: amount",
        Step::SensorStage,
        Number::NoiseReduction,
    ),
    Setting {
        name: "Fix hot pixels (a switch)",
        step: Step::SensorStage,
        control: Control::Switch(|state, is_on| {
            state.sensor_stage.hot_pixel_fix = HotPixelFix::new(1, is_on)?;
            Ok(())
        }),
    },
];

impl Setting {
    /// Changes the setting to the `step`th of so many places, each of which is another than the one before.
    fn set(
        &self,
        state: &mut State,
        as_shot: Option<Light>,
        step: usize,
        places: usize,
    ) -> Result<(), MeasureError> {
        // Never the very start, where some settings leave out their work.
        let share = (step + 1) as f32 / places as f32;
        match self.control {
            Control::Slider(number) => {
                let (start, end) = number.places().into_inner();
                let stops = (share * (end - start) / number.step()).round();
                let place = (start + stops * number.step()).min(end);
                let shown = Shown {
                    as_shot,
                    point: None,
                };
                let moved = number.move_to(state, self.step, shown, place);
                moved.ok_or(MeasureError::NoPreview)
            }
            Control::Curve(part) => {
                drag_curve(state, self.step, part, share).ok_or(MeasureError::NoPreview)
            }
            Control::Switch(set) => Ok(set(state, step % 2 == 1)?),
        }
    }

    fn moves(&self) -> bool {
        !matches!(self.control, Control::Switch(_))
    }
}

/// Drags a part of the second point of this curve up by this share of a stop, as the pointer does it in the window.
fn drag_curve(state: &mut State, step: Step, part: Part, share: f32) -> Option<()> {
    const SECOND: usize = 1;
    let curve = numbers::curve(state, step)?;
    let point = curve.points().get(SECOND)?;
    let from = match part {
        Part::Point => place(point.at),
        Part::Handle => handle_place(point, Side::Right)?,
    };
    let mut hold = Hold::new(curve, Some(SECOND), from)?;
    // The first movement is more than that of an unsteady hand.
    hold.moved_to((from.0, from.1 - STOP))?;
    let curve = hold.moved_to((from.0, from.1 - share * STOP))?;
    numbers::set_curve(state, step, curve)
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
    let mut state = State::starting(sensor.calibration().highlight_room);
    let sharpening = EditKind::Sharpening(Sharpening::default());
    state.chain.edits.push(Edit::new(sharpening));
    SETTINGS
        .iter()
        .map(|setting| time_setting(setting, sensor, &state, (area, level), runs))
        .collect()
}

fn time_setting(
    setting: &Setting,
    sensor: &Arc<SensorValues>,
    state: &State,
    (area, level): (Size, Level),
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    // Each movement goes to a place where the control was not yet.
    let places = 3 * runs + 2;
    let calibration = sensor.calibration();
    let as_shot = Light::from_levels(&calibration.white_balance, &calibration.colors);
    let mut looks = (0..places).map(|step| {
        let mut state = state.clone();
        let set = setting.set(&mut state, as_shot, step, places);
        set.map(|()| Look::from(&state))
    });
    let mut next = || looks.next().ok_or(MeasureError::NoPreview)?;
    let mut window = Measured::open(sensor, next()?, setting.step, (area, level))?;
    let mut first = None;
    let (mut quick, mut half) = (Vec::new(), Vec::new());
    if setting.moves() {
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
