//! The settings that are numbers, each with a slider and a field: what they are called, how their sliders are divided,
//! how they are written, and where they are in a photo's state. Their ranges come from `editor_core`.

use std::ops::RangeInclusive;

use editor_core::compose::Compose;
use editor_core::develop::{SensorStage, WhiteBalanceSetting};
use editor_core::edit::EditKind;
use editor_core::export::JpegQuality;
use editor_core::exposure::Exposure;
use editor_core::frame::Framing;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::placing::Placing;
use editor_core::setting::{NumberSetting, WholeNumberSetting};
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::state::{State, Step};
use editor_core::tone_curve::ToneCurve;
use editor_core::white_balance::{ChosenLight, Light};

use crate::curve_changes::{self, Axis, allowed, is_between, set_point};

/// A temperature is a million divided by its place on the slider, which is below 0 so that warmer pictures are to the
/// right. Equal distances then look about equally large.
const MIRED: f32 = -1e6;

/// The slider for the temperature gives multiples of this many kelvin.
const KELVIN_STEP: f32 = 10.0;

/// What the numbers shown depend on besides the photo's state.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    /// The light that the camera found, if its levels suit any.
    pub as_shot: Option<Light>,
    /// The selected point of the tone curve that is shown, if any.
    pub point: Option<usize>,
    /// The size of the photo and the ratio set in the camera. Without them, the angle of a compose edit cannot be set.
    pub framing: Option<Framing>,
}

/// A setting that is a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    /// The stops of an exposure edit.
    Exposure,
    /// The temperature of the white balance.
    Temperature,
    /// The tint of the white balance.
    Tint,
    /// The amount of noise reduction.
    NoiseReduction,
    /// The amount of a sharpening edit.
    SharpeningAmount,
    /// Its detail size.
    DetailSize,
    /// Its noise threshold.
    NoiseThreshold,
    /// Its detail limit.
    DetailLimit,
    /// The chroma setting of a tone curve.
    Chroma,
    /// The input of the curve's selected point.
    PointInput,
    /// Its output.
    PointOutput,
    /// The angle of a compose edit.
    Angle,
    /// The quality of JPEG files. It belongs to no step: the export panel has it.
    JpegQuality,
}

impl Number {
    /// Every one that a step has.
    pub const ALL: [Self; 12] = [
        Self::Exposure,
        Self::Temperature,
        Self::Tint,
        Self::NoiseReduction,
        Self::SharpeningAmount,
        Self::DetailSize,
        Self::NoiseThreshold,
        Self::DetailLimit,
        Self::Chroma,
        Self::PointInput,
        Self::PointOutput,
        Self::Angle,
    ];

    /// What the user calls it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Exposure => "Exposure",
            Self::Temperature => "Temperature",
            Self::Tint => "Tint",
            Self::NoiseReduction => "Noise reduction",
            Self::SharpeningAmount => "Amount",
            Self::DetailSize => "Detail size",
            Self::NoiseThreshold => "Noise threshold",
            Self::DetailLimit => "Detail limit",
            Self::Chroma => "Chroma",
            Self::PointInput => "Input",
            Self::PointOutput => "Output",
            Self::Angle => "Angle",
            Self::JpegQuality => "Quality",
        }
    }

    /// What it is counted in, if that has a name.
    pub fn unit(self) -> Option<&'static str> {
        match self {
            Self::Exposure | Self::PointInput | Self::PointOutput => Some("stops"),
            Self::Temperature => Some("K"),
            Self::Angle => Some("°"),
            _ => None,
        }
    }

    /// Tells its field from the others in the window.
    pub fn field(self) -> &'static str {
        match self {
            Self::Exposure => "exposure",
            Self::Temperature => "temperature",
            Self::Tint => "tint",
            Self::NoiseReduction => "noise reduction",
            Self::SharpeningAmount => "sharpening amount",
            Self::DetailSize => "detail size",
            Self::NoiseThreshold => "noise threshold",
            Self::DetailLimit => "detail limit",
            Self::Chroma => "chroma",
            Self::PointInput => "point input",
            Self::PointOutput => "point output",
            Self::Angle => "angle",
            Self::JpegQuality => "jpeg quality",
        }
    }

    /// What it may be. For a point of a curve, that depends on the others too ([`allowed`](Self::allowed)).
    pub fn setting(self) -> NumberSetting {
        match self {
            Self::Exposure => Exposure::STOPS,
            Self::Temperature => ChosenLight::TEMPERATURE,
            Self::Tint => ChosenLight::TINT,
            Self::NoiseReduction => NoiseReduction::AMOUNT,
            Self::SharpeningAmount => Sharpening::AMOUNT,
            Self::DetailSize => Sharpening::DETAIL_SIZE,
            Self::NoiseThreshold => Sharpening::NOISE_THRESHOLD,
            Self::DetailLimit => Sharpening::DETAIL_LIMIT,
            Self::Chroma => ToneCurve::CHROMA,
            Self::PointInput | Self::PointOutput => ToneCurve::GRID,
            Self::Angle => Compose::ANGLE,
            Self::JpegQuality => {
                let WholeNumberSetting { min, max, default } = JpegQuality::SETTING;
                let [min, max, default] = [min, max, default].map(f32::from);
                NumberSetting { min, max, default }
            }
        }
    }

    /// Which number of a curve's point it is. `None` for any other setting.
    fn axis(self) -> Option<Axis> {
        match self {
            Self::PointInput => Some(Axis::Input),
            Self::PointOutput => Some(Axis::Output),
            _ => None,
        }
    }

    /// Whether it has a slider. A point is moved on the curve's grid instead.
    pub fn has_slider(self) -> bool {
        self.axis().is_none()
    }

    /// What it may be in this step, as the rest of the state is now.
    pub fn allowed(self, state: &State, step: Step, shown: Shown) -> NumberSetting {
        let range = || allowed(curve(state, step)?, shown.point?, self.axis()?);
        range().unwrap_or(self.setting())
    }

    /// How many places on its slider make up 1. The temperature has none, since its slider is not even.
    fn places_per_unit(self) -> Option<f32> {
        match self {
            Self::Exposure => Some(3.0),
            Self::Temperature => None,
            Self::Tint | Self::JpegQuality => Some(1.0),
            Self::NoiseReduction | Self::Chroma | Self::PointInput | Self::PointOutput => {
                Some(100.0)
            }
            Self::SharpeningAmount | Self::DetailSize | Self::NoiseThreshold => Some(20.0),
            Self::DetailLimit | Self::Angle => Some(10.0),
        }
    }

    /// How far apart the places are where its slider stops.
    pub fn step(self) -> f32 {
        // For the temperature this is 10 K at the lowest, 20 K for a light bulb and 75 K for daylight.
        self.places_per_unit().map_or(2.5, |_| 1.0)
    }

    /// The places that its slider covers.
    pub fn places(self) -> RangeInclusive<f32> {
        let NumberSetting { min, max, .. } = self.setting();
        self.raw_place(min)..=self.raw_place(max)
    }

    fn raw_place(self, value: f32) -> f32 {
        let even = self.places_per_unit().map(|places| value * places);
        even.unwrap_or(MIRED / value)
    }

    /// Where its slider is for this value. One that is not allowed is shown at the nearest end.
    pub fn place(self, value: f32) -> f32 {
        let NumberSetting { min, max, .. } = self.setting();
        self.raw_place(value.clamp(min, max))
    }

    /// The value at this place of its slider.
    pub fn value_at(self, place: f32) -> f32 {
        match self.places_per_unit() {
            // Dividing gives the number closest to the decimal one, which multiplying by 0.05 would not.
            Some(places) => place / places,
            None => (MIRED / place / KELVIN_STEP).round() * KELVIN_STEP,
        }
    }

    /// The value as its field shows it: thirds of a stop with two decimals, the numbers of a curve's point and an
    /// angle with up to two, and anything else exactly.
    pub fn text(self, value: f32) -> String {
        if self.axis().is_some() || self == Self::Angle {
            return format!("{}", (value * 100.0).round() / 100.0 + 0.0);
        }
        let thirds = value * 3.0;
        let is_third = thirds.round() / 3.0 == value && thirds.round() % 3.0 != 0.0;
        if self == Self::Exposure && is_third {
            format!("{value:.2}")
        } else {
            // Without the sign of a negative zero.
            format!("{}", value + 0.0)
        }
    }

    /// Those of this step, in the order in which they are shown. `point` is the selected one of a tone curve, if any.
    /// The input of an end is not among them, since it cannot change.
    pub fn of_step(state: &State, step: Step, point: Option<usize>) -> &'static [Self] {
        let edit = match step {
            Step::SensorStage => {
                return &[Self::Temperature, Self::Tint, Self::NoiseReduction];
            }
            Step::Edit(at) => state.chain.edits.get(at),
        };
        match edit.map(|edit| &edit.kind) {
            Some(EditKind::Exposure(_)) => &[Self::Exposure],
            Some(EditKind::Sharpening(_)) => &[
                Self::SharpeningAmount,
                Self::DetailSize,
                Self::NoiseThreshold,
                Self::DetailLimit,
            ],
            Some(EditKind::ToneCurve(curve)) => match point {
                Some(point) if is_between(curve, point) => {
                    &[Self::PointInput, Self::PointOutput, Self::Chroma]
                }
                Some(point) if point < curve.points().len() => &[Self::PointOutput, Self::Chroma],
                _ => &[Self::Chroma],
            },
            Some(EditKind::Compose(_)) => &[Self::Angle],
            None => &[],
        }
    }

    /// Its value in this step. `None` if the step has no such setting, or if the camera's levels suit no light.
    pub fn get(self, state: &State, step: Step, shown: Shown) -> Option<f32> {
        if !Self::of_step(state, step, shown.point).contains(&self) {
            return None;
        }
        let stage = &state.sensor_stage;
        match self {
            Self::Temperature => shown_light(stage, shown.as_shot).map(|light| light.temperature),
            Self::Tint => shown_light(stage, shown.as_shot).map(|light| light.tint),
            Self::NoiseReduction => Some(stage.noise_reduction.amount()),
            _ => match &edit_at(step).and_then(|at| state.chain.edits.get(at))?.kind {
                EditKind::Exposure(exposure) => Some(exposure.stops()),
                EditKind::Sharpening(sharpening) => {
                    self.among(&mut sharpening.settings()).map(|value| *value)
                }
                EditKind::ToneCurve(curve) => match self.axis() {
                    Some(axis) => Some(axis.of(curve.points().get(shown.point?)?.at)),
                    None => Some(curve.chroma()),
                },
                EditKind::Compose(compose) => Some(compose.angle()),
            },
        }
    }

    /// The one of these settings that it is.
    fn among(self, settings: &mut SharpeningSettings) -> Option<&mut f32> {
        match self {
            Self::SharpeningAmount => Some(&mut settings.amount),
            Self::DetailSize => Some(&mut settings.detail_size),
            Self::NoiseThreshold => Some(&mut settings.noise_threshold),
            Self::DetailLimit => Some(&mut settings.detail_limit),
            _ => None,
        }
    }

    /// Gives it this value in this step. `None` if that is not allowed, or the step has no such setting. Nothing
    /// changes then.
    ///
    /// With a white balance as shot, the other of its two numbers becomes what was shown, or the closest allowed.
    pub fn set(self, state: &mut State, step: Step, shown: Shown, value: f32) -> Option<()> {
        if !Self::of_step(state, step, shown.point).contains(&self) {
            return None;
        }
        let stage = &mut state.sensor_stage;
        match self {
            Self::Temperature | Self::Tint => {
                let light = shown_light(stage, shown.as_shot);
                let light = light.unwrap_or(ChosenLight::default().light());
                let chosen = if self == Self::Temperature {
                    ChosenLight::new(value, closest(ChosenLight::TINT, light.tint))
                } else {
                    ChosenLight::new(closest(ChosenLight::TEMPERATURE, light.temperature), value)
                };
                stage.white_balance = WhiteBalanceSetting::Light(chosen.ok()?);
            }
            Self::NoiseReduction => {
                let version = stage.noise_reduction.version();
                stage.noise_reduction = NoiseReduction::new(version, value).ok()?;
            }
            Self::Angle => {
                let placing = Placing::new(&state.chain, edit_at(step)?, &shown.framing?)?;
                return set_compose(state, step, placing.with_angle(value).ok()?);
            }
            _ => match &mut edit_at(step)
                .and_then(|at| state.chain.edits.get_mut(at))?
                .kind
            {
                EditKind::Exposure(exposure) => {
                    *exposure = Exposure::new(exposure.version(), value).ok()?;
                }
                EditKind::Sharpening(sharpening) => {
                    let mut settings = sharpening.settings();
                    *self.among(&mut settings)? = value;
                    *sharpening = Sharpening::new(sharpening.version(), settings).ok()?;
                }
                EditKind::ToneCurve(curve) => {
                    *curve = match self.axis() {
                        Some(axis) => set_point(curve, shown.point?, axis, value)?,
                        None => curve_changes::with_chroma(curve, value)?,
                    };
                }
                EditKind::Compose(_) => return None,
            },
        }
        Some(())
    }

    /// The same for this place of its slider.
    pub fn move_to(self, state: &mut State, step: Step, shown: Shown, place: f32) -> Option<()> {
        self.set(state, step, shown, self.value_at(place))
    }
}

/// The light whose temperature and tint are shown. That of a photo as shot is rounded.
fn shown_light(stage: &SensorStage, as_shot: Option<Light>) -> Option<Light> {
    match stage.white_balance {
        WhiteBalanceSetting::Light(chosen) => Some(chosen.light()),
        WhiteBalanceSetting::AsShot => as_shot.map(|light| Light {
            temperature: light.temperature.round(),
            tint: (10.0 * light.tint).round() / 10.0,
        }),
    }
}

/// The tone curve that this step is. `None` if it is another.
pub fn curve(state: &State, step: Step) -> Option<&ToneCurve> {
    match &state.chain.edits.get(edit_at(step)?)?.kind {
        EditKind::ToneCurve(curve) => Some(curve),
        _ => None,
    }
}

/// Puts another tone curve in the place of this step, if that is one.
pub fn set_curve(state: &mut State, step: Step, curve: ToneCurve) -> Option<()> {
    match &mut state.chain.edits.get_mut(edit_at(step)?)?.kind {
        EditKind::ToneCurve(shown) => *shown = curve,
        _ => return None,
    }
    Some(())
}

/// Puts another compose edit in the place of this step, if that is one.
pub fn set_compose(state: &mut State, step: Step, compose: Compose) -> Option<()> {
    match &mut state.chain.edits.get_mut(edit_at(step)?)?.kind {
        EditKind::Compose(shown) => *shown = compose,
        _ => return None,
    }
    Some(())
}

/// The allowed value that is closest to this one.
fn closest(setting: NumberSetting, value: f32) -> f32 {
    value.clamp(setting.min, setting.max)
}

/// The place in the chain of the edit that this step is. `None` for the sensor stage.
fn edit_at(step: Step) -> Option<usize> {
    match step {
        Step::SensorStage => None,
        Step::Edit(at) => Some(at),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::edit::Edit;

    use super::*;
    use crate::editing::tests::framing;

    /// A light as a camera could find it, whose numbers are not round. The second point of the curve is selected.
    const AS_SHOT: Shown = Shown {
        as_shot: Some(Light {
            temperature: 2843.217,
            tint: -3.456,
        }),
        point: Some(1),
        framing: None,
    };

    /// The same for a photo of 600 x 400 pixels.
    fn as_shot() -> Shown {
        Shown {
            framing: Some(framing()),
            ..AS_SHOT
        }
    }

    /// The starting chain, sharpening and a compose edit.
    fn state() -> State {
        let mut state = State::starting(0.72);
        let sharpening = EditKind::Sharpening(Sharpening::default());
        state.chain.edits.push(Edit::new(sharpening));
        let compose = EditKind::Compose(Compose::default());
        state.chain.edits.push(Edit::new(compose));
        state
    }

    /// The step of that state which has this setting.
    fn step_of(number: Number) -> Result<Step, String> {
        let steps = [
            Step::SensorStage,
            Step::Edit(0),
            Step::Edit(1),
            Step::Edit(2),
            Step::Edit(3),
        ];
        let mut steps = steps
            .into_iter()
            .filter(|step| Number::of_step(&state(), *step, AS_SHOT.point).contains(&number));
        match (steps.next(), steps.next()) {
            (Some(step), None) => Ok(step),
            other => Err(format!("{number:?}: {other:?}")),
        }
    }

    #[test]
    fn test_every_number_starts_at_its_default() -> Result<(), Box<dyn Error>> {
        for number in Number::ALL {
            let step = step_of(number)?;
            let expected = match number {
                Number::Temperature => 2843.0,
                Number::Tint => -3.5,
                // Of the starting curve.
                Number::PointInput => -4.5,
                Number::PointOutput => -5.45,
                _ => number.setting().default,
            };
            assert_eq!(number.get(&state(), step, as_shot()), Some(expected));
            let elsewhere = if step == Step::Edit(1) { 0 } else { 1 };
            assert_eq!(number.get(&state(), Step::Edit(elsewhere), as_shot()), None);
            let mut state = state();
            let set = number.set(&mut state, Step::Edit(9), as_shot(), expected);
            assert!(set.is_none() && state == self::state());
        }
        Ok(())
    }

    #[test]
    fn test_set_changes_one_number_within_its_range() -> Result<(), Box<dyn Error>> {
        for number in Number::ALL {
            let step = step_of(number)?;
            let mut state = state();
            let NumberSetting { min, max, .. } = number.allowed(&state, step, as_shot());
            for value in [min, max, (min + max) / 2.0] {
                number
                    .set(&mut state, step, as_shot(), value)
                    .ok_or("not set")?;
                for other in Number::ALL {
                    let now = other.get(&state, step_of(other)?, as_shot());
                    let before = other.get(&self::state(), step_of(other)?, as_shot());
                    let expected = if other == number { Some(value) } else { before };
                    assert_eq!(now, expected, "{other:?} after {number:?}");
                }
            }
            let before = state.clone();
            for value in [min - 0.01, max + 0.01, f32::NAN, f32::INFINITY] {
                assert_eq!(number.set(&mut state, step, as_shot(), value), None);
                assert_eq!(state, before, "{number:?}: {value}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_slider_reaches_both_ends_and_every_stop_has_a_short_text() -> Result<(), Box<dyn Error>>
    {
        for number in Number::ALL.into_iter().filter(|number| number.has_slider()) {
            let (step, mut state) = (step_of(number)?, state());
            let NumberSetting { min, max, .. } = number.setting();
            let (start, end) = number.places().into_inner();
            let mut last = None;
            let stops = (0..).map(|at| start + at as f32 * number.step());
            for place in stops.take_while(|place| *place < end).chain([end]) {
                let moved = number.move_to(&mut state, step, as_shot(), place);
                moved.ok_or_else(|| format!("{number:?} at {place}"))?;
                let value = number.get(&state, step, as_shot()).ok_or("no value")?;
                assert!(number.text(value).len() <= 6, "{number:?}: {value}");
                assert!(last.is_none_or(|last| value > last), "{number:?}: {value}");
                assert_eq!(last.is_none(), value == min, "{number:?}: {value}");
                let error = (number.place(value) - place).abs();
                assert!(error <= 0.6 * number.step(), "{number:?}: {value}");
                last = Some(value);
            }
            assert_eq!(last, Some(max), "{number:?}");
        }
        Ok(())
    }

    #[test]
    fn test_first_number_set_keeps_the_other_as_it_was_shown() -> Result<(), Box<dyn Error>> {
        let set = |number: Number, as_shot, value| -> Result<Light, String> {
            let mut state = state();
            let shown = Shown {
                as_shot,
                ..Shown::default()
            };
            let set = number.set(&mut state, Step::SensorStage, shown, value);
            set.ok_or("not set")?;
            match state.sensor_stage.white_balance {
                WhiteBalanceSetting::Light(chosen) => Ok(chosen.light()),
                WhiteBalanceSetting::AsShot => Err("as shot".to_owned()),
            }
        };
        let light = |temperature, tint| Light { temperature, tint };
        let tint = set(Number::Tint, AS_SHOT.as_shot, 4.0)?;
        assert_eq!(tint, light(2843.0, 4.0));
        let temperature = set(Number::Temperature, AS_SHOT.as_shot, 3000.0)?;
        assert_eq!(temperature, light(3000.0, -3.5));
        // Shown, but outside what can be set.
        let odd = Some(light(1800.0, 130.0));
        assert_eq!(set(Number::Tint, odd, 4.0)?, light(2000.0, 4.0));
        assert_eq!(set(Number::Temperature, odd, 3000.0)?, light(3000.0, 100.0));
        // Levels of no light.
        assert_eq!(set(Number::Tint, None, 4.0)?, light(5500.0, 4.0));
        Ok(())
    }

    #[test]
    fn test_numbers_of_a_curve_follow_its_selected_point() {
        let of = |point| Number::of_step(&state(), Step::Edit(1), point);
        assert_eq!(of(None), [Number::Chroma]);
        for end in [0, 3] {
            assert_eq!(of(Some(end)), [Number::PointOutput, Number::Chroma]);
        }
        assert_eq!(of(Some(2)).len(), 3);
        assert_eq!(of(Some(4)), [Number::Chroma]);
    }

    #[test]
    fn test_place_of_a_value_out_of_range_is_the_nearest_end() {
        let places = Number::Temperature.places();
        assert_eq!(Number::Temperature.place(1000.0), *places.start());
        assert_eq!(Number::Temperature.place(40_000.0), *places.end());
        assert_eq!(Number::Tint.place(-150.0), -100.0);
    }

    #[test]
    fn test_text_rounds_only_thirds_of_a_stop() {
        for (stops, text) in [
            (0.0, "0"),
            (-0.0, "0"),
            (1.0, "1"),
            (-2.0 / 3.0, "-0.67"),
            (4.0 / 3.0, "1.33"),
            (0.125, "0.125"),
            (-0.37, "-0.37"),
            (5.0, "5"),
        ] {
            assert_eq!(Number::Exposure.text(stops), text);
        }
        for (stops, text) in [(-4.5, "-4.5"), (-0.001, "0"), (0.719_999, "0.72")] {
            assert_eq!(Number::PointInput.text(stops), text);
        }
        assert_eq!(Number::DetailSize.text(1.0 / 3.0), "0.33333334");
        assert_eq!(Number::Angle.text(-3.4567), "-3.46");
        assert_eq!(Number::Angle.text(-0.001), "0");
        assert_eq!(Number::Temperature.text(5243.5), "5243.5");
    }

    #[test]
    fn test_field_is_different_for_every_number() {
        let fields: std::collections::HashSet<_> = Number::ALL.map(Number::field).into();
        assert_eq!(fields.len(), Number::ALL.len());
        assert!(!fields.contains(Number::JpegQuality.field()));
    }
}
