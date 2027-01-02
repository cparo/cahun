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
use editor_core::compose::{Compose, Placed};
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;
use editor_core::hot_pixels::HotPixelFix;
use editor_core::placing::{End, Grip, Placing};
use editor_core::preview::{KeptImages, KeptStage};
use editor_core::sensor::SensorValues;
use editor_core::sharpening::Sharpening;
use editor_core::state::{State, Step};
use editor_core::white_balance::Light;
use editor_core::workers::{RightOfWay, Workers};

use crate::compose_view::picture_place;
use crate::curve_changes::Side;
use crate::curve_pointer::{Hold, STOP, handle_place, place};
use crate::error::MeasureError;
use crate::numbers::{self, Number, Shown};
use crate::picture::Picture;
use crate::previews::{Job, Previews, Sides, Size, View, Wanted};
use crate::rendering::{ExactWork, LeftWork, Look, QuickWork};
use crate::wipe::Wipe;
use crate::zoom::{Anchor, Level, Zoom};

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
    /// The pointer, which turns the photo with the protractor around a pivot beside the middle of the frame.
    Protractor,
    /// A switch, which does not move.
    Switch(fn(&mut State, bool) -> Result<(), EditError>),
}

const EXPOSURE: Step = Step::Edit(0);
const CURVE: Step = Step::Edit(1);
const COMPOSE: Step = Step::Edit(2);
const SHARPENING: Step = Step::Edit(3);

/// A setting that is a number.
const fn slider(name: &'static str, step: Step, number: Number) -> Setting {
    Setting {
        name,
        step,
        control: Control::Slider(number),
    }
}

/// Every setting that changes how a photo looks.
const SETTINGS: [Setting; 14] = [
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
    slider("Compose: angle", COMPOSE, Number::Angle),
    Setting {
        name: "Compose: the protractor",
        step: COMPOSE,
        control: Control::Protractor,
    },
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
        shown: Shown,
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
                let moved = number.move_to(state, self.step, shown, place);
                moved.ok_or(MeasureError::NoPreview)
            }
            Control::Curve(part) => {
                drag_curve(state, self.step, part, share).ok_or(MeasureError::NoPreview)
            }
            Control::Protractor => turn(state, shown, share).ok_or(MeasureError::NoPreview),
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

/// The pivot of the protractor in a photo of this size: a third of the way from its top left corner.
fn pivot((width, height): (usize, usize)) -> [f64; 2] {
    [width as f64 / 3.0, height as f64 / 3.0]
}

/// Turns the photo around that pivot by this share of a quarter turn, as the pointer does it in the window.
fn turn(state: &mut State, shown: Shown, share: f32) -> Option<()> {
    let (framing, Step::Edit(at)) = (shown.framing?, COMPOSE) else {
        return None;
    };
    let placing = Placing::new(&state.chain, at, &framing)?;
    let (sin, cos) = (f64::from(share) * std::f64::consts::FRAC_PI_2).sin_cos();
    let edit = placing.turned_by(
        pivot(framing.size()),
        [300.0, 0.0],
        [300.0 * cos, 300.0 * sin],
    );
    state.chain.edits.get_mut(at)?.kind = EditKind::Compose(edit?);
    Some(())
}

/// Measures the previews of a photo that has the chain it opens with, sharpening and another exposure edit, for a photo area of this width and
/// height in physical pixels, which shows the middle of the photo at this level. Each is made `runs` times. At 100% and
/// above there are none with half the width and height.
///
/// With `has_wipe`, the wipe is shown, so that each preview needs a second picture, and the last entry is the time from
/// selecting another step to its left side. Since the wipe is hidden if nothing changes the image after a step, another exposure edit
/// comes after sharpening, with and without it.
///
/// With an `angle`, a compose edit that turns the photo by it and places a frame comes before sharpening, which then reads
/// beyond that frame.
///
/// An export that runs meanwhile has to give way to `right_of_way`, as in the window.
///
/// # Errors
///
/// When a setting or a preview fails.
pub fn time_previews(
    sensor: &Arc<SensorValues>,
    area: (u32, u32),
    level: Level,
    has_wipe: bool,
    angle: Option<f32>,
    runs: usize,
    right_of_way: &RightOfWay,
) -> Result<Vec<PreviewTimes>, MeasureError> {
    let mut state = State::opening(sensor);
    // A photo that was cropped in the camera has a compose edit after these. Sharpening reads beyond the frame either way.
    let after_curve = state.chain.edits.split_off(2);
    // It is skipped without an angle, so that the steps after it stay the same.
    let full = Framing::of(sensor).size();
    let turning = Edit {
        enabled: angle.is_some(),
        ..Edit::new(EditKind::Compose(turned(full, angle.unwrap_or_default())?))
    };
    state.chain.edits.push(turning);
    let sharpening = EditKind::Sharpening(Sharpening::default());
    state.chain.edits.push(Edit::new(sharpening));
    // The same chain with and without the wipe, so that both can be compared.
    let exposure = Exposure::new(1, 1.0 / 3.0)?;
    let last = Edit::new(EditKind::Exposure(exposure));
    state.chain.edits.push(last);
    state.chain.edits.extend(after_curve);
    let shown = Shows {
        area,
        level,
        has_wipe,
        right_of_way: right_of_way.clone(),
    };
    let times = SETTINGS
        .iter()
        .map(|setting| time_setting(setting, sensor, &state, shown.clone(), runs));
    let mut times: Vec<PreviewTimes> = times.collect::<Result<_, _>>()?;
    if has_wipe {
        times.push(time_selecting(sensor, &state, shown, runs)?);
    } else {
        times.push(time_frame(sensor, &state, shown.clone(), runs)?);
        times.push(time_composing(sensor, &state, shown, runs)?);
    }
    Ok(times)
}

/// A compose edit that turns a photo of this size by this angle, with the largest frame of its ratio that fits.
fn turned((width, height): (usize, usize), angle: f32) -> Result<Compose, EditError> {
    let (width, height) = (width as f64, height as f64);
    let placed = Placed::new([width / 2.0, height / 2.0], [width, height])?;
    Ok(Compose::default()
        .with_angle(angle)?
        .with_placed(Some(placed)))
}

/// What is shown of the photo.
#[derive(Debug, Clone)]
struct Shows {
    /// The width and height of its area, in physical pixels.
    area: Size,
    level: Level,
    has_wipe: bool,
    /// Goes before exports that run meanwhile.
    right_of_way: RightOfWay,
}

/// How a photo is shown while its compose edit is in use, which that applies.
fn composed(state: &mut State, sensor: &SensorValues) -> Result<Look, MeasureError> {
    let Step::Edit(at) = COMPOSE else {
        return Err(MeasureError::NoPreview);
    };
    state.chain.edits[at].enabled = true;
    let opened = state.chain.opened(at, &Framing::of(sensor));
    Ok(Look {
        chain: opened.ok_or(MeasureError::NoPreview)?,
        ..Look::from(&*state)
    })
}

/// Drags a corner of the compose edit's frame. What is shown has all that is needed, so this is only the work on the window's own
/// thread, and no preview may be due.
fn time_frame(
    sensor: &Arc<SensorValues>,
    state: &State,
    shown: Shows,
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    let (mut state, Step::Edit(at)) = (state.clone(), COMPOSE) else {
        return Err(MeasureError::NoPreview);
    };
    let framing = Framing::of(sensor);
    let look = composed(&mut state, sensor)?;
    let mut window = Measured::open(sensor, look.clone(), COMPOSE, shown)?;
    let start = Placing::new(&state.chain, at, &framing).ok_or(MeasureError::NoPreview)?;
    let corner = Grip {
        across: Some(End::End),
        down: Some(End::End),
    };
    // The preview of the picture itself, of which there is only one.
    window.next(&look, true);
    let mut quick = Vec::new();
    for step in 1..=runs {
        let began = Instant::now();
        let back = -(step as f64) / (2 * runs) as f64;
        let size = [framing.size().0 as f64, framing.size().1 as f64];
        let edit = start.dragged(corner, size.map(|side| side * back));
        state.chain.edits[at].kind = EditKind::Compose(edit);
        let look = composed(&mut state, sensor)?;
        if !window.next(&look, true).is_empty() {
            return Err(MeasureError::NoPreview);
        }
        quick.push(began.elapsed());
    }
    Ok(PreviewTimes {
        setting: "Compose: the frame",
        first: None,
        quick,
        half: Vec::new(),
        exact: Vec::new(),
    })
}

/// Selects the compose edit, which then shows what lies beyond its frame too.
fn time_composing(
    sensor: &Arc<SensorValues>,
    state: &State,
    shown: Shows,
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    let (before, mut state) = (Look::from(state), state.clone());
    let look = composed(&mut state, sensor)?;
    let mut quick = Vec::new();
    for _ in 0..runs {
        let mut window = Measured::open(sensor, before.clone(), COMPOSE, shown.clone())?;
        quick.push(window.quick(look.clone(), false)?);
    }
    Ok(PreviewTimes {
        setting: "Compose selected",
        first: None,
        quick,
        half: Vec::new(),
        exact: Vec::new(),
    })
}

/// Selects the steps before the last in turn, each of which needs another left side.
fn time_selecting(
    sensor: &Arc<SensorValues>,
    state: &State,
    shown: Shows,
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    let look = Look::from(state);
    let mut window = Measured::open(sensor, look.clone(), CURVE, shown)?;
    let steps = [EXPOSURE, CURVE, SHARPENING].into_iter().cycle();
    let times = steps.take(runs).map(|step| window.left(step, &look));
    Ok(PreviewTimes {
        setting: "Another step selected",
        first: None,
        quick: Vec::new(),
        half: Vec::new(),
        exact: times.collect::<Result<_, _>>()?,
    })
}

fn time_setting(
    setting: &Setting,
    sensor: &Arc<SensorValues>,
    state: &State,
    shown: Shows,
    runs: usize,
) -> Result<PreviewTimes, MeasureError> {
    // Each movement goes to a place where the control was not yet.
    let places = 3 * runs + 2;
    let calibration = sensor.calibration();
    let numbers = Shown {
        as_shot: Light::from_levels(&calibration.white_balance, &calibration.colors),
        point: None,
        framing: Some(Framing::of(sensor)),
    };
    let mut looks = (0..places).map(|step| {
        let mut state = state.clone();
        setting.set(&mut state, numbers, step, places)?;
        if setting.step == COMPOSE {
            return composed(&mut state, sensor);
        }
        Ok(Look::from(&state))
    });
    let mut next = || looks.next().ok_or(MeasureError::NoPreview)?;
    let opened = next()?;
    let mut window = Measured::open(sensor, opened.clone(), setting.step, shown.clone())?;
    if setting.step == COMPOSE {
        let size = Framing::of(sensor).size();
        let middle = [size.0 as f64 / 2.0, size.1 as f64 / 2.0];
        let is_around = matches!(setting.control, Control::Protractor);
        window.hold(&opened, if is_around { pivot(size) } else { middle });
    }
    let mut first = None;
    let (mut quick, mut half) = (Vec::new(), Vec::new());
    if setting.moves() {
        first = Some(window.quick(next()?, false)?);
        for _ in 0..runs {
            quick.push(window.quick(next()?, false)?);
        }
        if !shown.level.is_full_size() {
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
    shown: Shows,
    /// What keeps this place of the photo where it is during movements.
    held: Option<(Anchor, [f64; 2])>,
}

impl Measured {
    fn open(
        sensor: &Arc<SensorValues>,
        look: Look,
        selected: Step,
        shown: Shows,
    ) -> Result<Self, MeasureError> {
        let work = ExactWork {
            sensor: Arc::clone(sensor),
            stage: None,
            look,
            size: None,
            left: None,
        };
        let finished = work.run(&Workers::all())?;
        Ok(Self {
            sensor: Arc::clone(sensor),
            stage: finished.stage,
            kept: KeptImages::default(),
            previews: Previews::new(finished.look),
            selected,
            shown,
            held: None,
        })
    }

    /// From now on, this place of the photo stays during movements where it is with this look, as while the photo is turned.
    fn hold(&mut self, look: &Look, place: [f64; 2]) {
        let frame = look.frame(self.stage.framing());
        let (zoom, full) = self.zoom(look);
        let anchor = zoom.anchor(picture_place(&frame, place), full, self.shown.area);
        self.held = Some((anchor, place));
    }

    /// The photo in the middle, as for one that was just opened, and its full size with this look.
    fn zoom(&self, look: &Look) -> (Zoom, Size) {
        let (width, height) = look.frame(self.stage.framing()).size();
        let full = (width as u32, height as u32);
        let mut zoom = Zoom::default();
        zoom.zoom_to(self.shown.level, full, self.shown.area);
        (zoom, full)
    }

    /// What is visible of the photo with this look.
    fn view(&self, look: &Look, is_moving: bool) -> Option<View> {
        let ((mut zoom, full), area) = (self.zoom(look), self.shown.area);
        if let Some((anchor, place)) = self.held.filter(|_| is_moving) {
            let frame = look.frame(self.stage.framing());
            zoom = zoom.held_by(anchor, picture_place(&frame, place));
        }
        let line = Wipe::default().line(&zoom.place(full, area), area);
        let line = line.filter(|_| self.left_look(look).is_some());
        zoom.view(full, area, line.map(|line| line.x))
    }

    /// How the left side of the wipe is to look, if it is shown.
    fn left_look(&self, look: &Look) -> Option<Look> {
        // While a compose edit is in use, the wipe is hidden.
        let is_shown = self.shown.has_wipe && self.selected != COMPOSE;
        look.after(self.selected).filter(|_| is_shown)
    }

    /// The jobs for this look.
    fn next(&mut self, look: &Look, is_moving: bool) -> Vec<Job> {
        let wanted = Wanted {
            edits: look.clone(),
            left: self.left_look(look),
            is_moving,
            is_urgent: false,
            is_costly: !self.stage.suits(&look.sensor_stage),
            view: self.view(look, is_moving),
            is_full_size: self.shown.level.is_full_size(),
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
            right_of_way: self.shown.right_of_way.clone(),
        };
        let done = on_thread(move || work.run(&Workers::all()))??;
        self.kept = done.kept;
        let pictures = Some(done.pictures);
        if !self.previews.quick_ended(ticket, pictures, Instant::now()) {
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
            Job::Exact(ticket, size, has_left, switch) => Some((ticket, size, has_left, switch)),
            _ => None,
        });
        let (ticket, size, has_left, switch) = job.ok_or(MeasureError::NoPreview)?;
        let work = ExactWork {
            sensor: Arc::clone(&self.sensor),
            stage: Some(Arc::clone(&self.stage)),
            look,
            size,
            left: has_left.then_some(self.selected),
        };
        let workers = Workers::all().abandoned_by(&switch);
        let finished = on_thread(move || work.run(&workers))??;
        let left = finished.left.map(|left| left.picture);
        let pictures = finished.picture.map(|right| Sides { left, right });
        if !self.previews.exact_ended(ticket, Ok(pictures)) {
            return Err(MeasureError::NoPreview);
        }
        let time = start.elapsed();
        self.stage = finished.stage;
        Ok(time)
    }

    /// How long it takes from selecting this step to the left side of the wipe.
    fn left(&mut self, step: Step, look: &Look) -> Result<Duration, MeasureError> {
        // The photo itself is there before.
        if let Some(Job::Reduce(ticket, size, ..)) = self.next(look, false).pop() {
            let image = self.stage.finish(&look.chain, &Workers::all())?;
            let frame = look.frame(self.stage.framing());
            let right = Arc::new(Picture::new(&image, size, frame, &Workers::all())?);
            let pictures = Ok(Some(Sides { left: None, right }));
            self.previews.exact_ended(ticket, pictures);
        }
        self.selected = step;
        let start = Instant::now();
        let Some(Job::Left(ticket, size, switch)) = self.next(look, false).pop() else {
            return Err(MeasureError::NoPreview);
        };
        let work = LeftWork {
            sensor: Arc::clone(&self.sensor),
            stage: Arc::clone(&self.stage),
            look: look.after(step).ok_or(MeasureError::NoPreview)?,
            image: None,
            size,
        };
        let workers = Workers::all().abandoned_by(&switch);
        let done = on_thread(move || work.run(&workers))??;
        self.previews.left_ended(ticket, Some(done.left.picture));
        Ok(start.elapsed())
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
        for (level, halves, has_wipe, angle) in [
            (Level::Fit, 1, false, None),
            (Level::Full, 0, false, None),
            (Level::Fit, 1, true, None),
            (Level::Full, 0, true, None),
            (Level::Fit, 1, true, Some(5.0)),
        ] {
            let times = time_previews(
                &sensor()?,
                (6, 6),
                level,
                has_wipe,
                angle,
                2,
                &RightOfWay::default(),
            )?;
            // Selecting another step with the wipe, and a compose edit without it, whose frame moves too.
            let more = if has_wipe { 1 } else { 2 };
            assert_eq!(times.len(), SETTINGS.len() + more);
            let (of_frame, times): (Vec<_>, Vec<_>) = (times.into_iter()).partition(|times| {
                matches!(times.setting, "Compose: the frame" | "Compose selected")
            });
            for times in of_frame {
                assert_eq!((times.quick.len(), times.exact.len()), (2, 0));
            }
            for times in times {
                let moves = !times.setting.contains("switch") && !times.setting.contains("step");
                let (quick, half) = if moves { (2, halves) } else { (0, 0) };
                assert_eq!(times.first.is_some(), moves);
                assert_eq!(times.quick.len(), quick, "{}", times.setting);
                assert_eq!(times.half.len(), half, "{}", times.setting);
                assert_eq!(times.exact.len(), 2, "{}", times.setting);
            }
        }
        Ok(())
    }
}
