//! The settings that are numbers, each with a slider and a field: what they are called, how their sliders are divided,
//! how they are written, and where they are in a photo's state. Their ranges come from `editor_core`.

use std::ops::RangeInclusive;

use editor_core::develop::{SensorStage, WhiteBalanceSetting};
use editor_core::edit::EditKind;
use editor_core::exposure::Exposure;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::setting::NumberSetting;
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::state::{State, Step};
use editor_core::white_balance::{ChosenLight, Light};

/// A temperature is a million divided by its place on the slider, which is below 0 so that warmer pictures are to the
/// right. Equal distances then look about equally large.
const MIRED: f32 = -1e6;

/// The slider for the temperature gives multiples of this many kelvin.
const KELVIN_STEP: f32 = 10.0;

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
}

impl Number {
    /// Every one.
    pub const ALL: [Self; 8] = [
        Self::Exposure,
        Self::Temperature,
        Self::Tint,
        Self::NoiseReduction,
        Self::SharpeningAmount,
        Self::DetailSize,
        Self::NoiseThreshold,
        Self::DetailLimit,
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
        }
    }

    /// What it is counted in, if that has a name.
    pub fn unit(self) -> Option<&'static str> {
        match self {
            Self::Exposure => Some("stops"),
            Self::Temperature => Some("K"),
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
        }
    }

    /// What it may be.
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
        }
    }

    /// How many places on its slider make up 1. The temperature has none, since its slider is not even.
    fn places_per_unit(self) -> Option<f32> {
        match self {
            Self::Exposure => Some(3.0),
            Self::Temperature => None,
            Self::Tint => Some(1.0),
            Self::NoiseReduction => Some(100.0),
            Self::SharpeningAmount | Self::DetailSize | Self::NoiseThreshold => Some(20.0),
            Self::DetailLimit => Some(10.0),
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
    fn value_at(self, place: f32) -> f32 {
        match self.places_per_unit() {
            // Dividing gives the number closest to the decimal one, which multiplying by 0.05 would not.
            Some(places) => place / places,
            None => (MIRED / place / KELVIN_STEP).round() * KELVIN_STEP,
        }
    }

    /// The value as its field shows it: thirds of a stop with two decimals, and anything else exactly.
    pub fn text(self, value: f32) -> String {
        let thirds = value * 3.0;
        let is_third = thirds.round() / 3.0 == value && thirds.round() % 3.0 != 0.0;
        if self == Self::Exposure && is_third {
            format!("{value:.2}")
        } else {
            // Without the sign of a negative zero.
            format!("{}", value + 0.0)
        }
    }

    /// Those of this step, in the order in which they are shown.
    pub fn of_step(state: &State, step: Step) -> &'static [Self] {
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
            Some(EditKind::ToneCurve(_)) | None => &[],
        }
    }

    /// Its value in this step. `as_shot` is the light that the camera found. `None` if the step has no such setting, or
    /// if the camera's levels suit no light.
    pub fn get(self, state: &State, step: Step, as_shot: Option<Light>) -> Option<f32> {
        if !Self::of_step(state, step).contains(&self) {
            return None;
        }
        let stage = &state.sensor_stage;
        match self {
            Self::Temperature => shown_light(stage, as_shot).map(|light| light.temperature),
            Self::Tint => shown_light(stage, as_shot).map(|light| light.tint),
            Self::NoiseReduction => Some(stage.noise_reduction.amount()),
            _ => match &edit_at(step).and_then(|at| state.chain.edits.get(at))?.kind {
                EditKind::Exposure(exposure) => Some(exposure.stops()),
                EditKind::Sharpening(sharpening) => {
                    self.among(&mut sharpening.settings()).map(|value| *value)
                }
                EditKind::ToneCurve(_) => None,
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
    pub fn set(
        self,
        state: &mut State,
        step: Step,
        as_shot: Option<Light>,
        value: f32,
    ) -> Option<()> {
        if !Self::of_step(state, step).contains(&self) {
            return None;
        }
        let stage = &mut state.sensor_stage;
        match self {
            Self::Temperature | Self::Tint => {
                let light = shown_light(stage, as_shot);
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
                EditKind::ToneCurve(_) => return None,
            },
        }
        Some(())
    }

    /// The same for this place of its slider.
    pub fn move_to(
        self,
        state: &mut State,
        step: Step,
        as_shot: Option<Light>,
        place: f32,
    ) -> Option<()> {
        self.set(state, step, as_shot, self.value_at(place))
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

    /// A light as a camera could find it, whose numbers are not round.
    const AS_SHOT: Option<Light> = Some(Light {
        temperature: 2843.217,
        tint: -3.456,
    });

    /// The starting chain and sharpening.
    fn state() -> State {
        let mut state = State::starting(0.72);
        let sharpening = EditKind::Sharpening(Sharpening::default());
        state.chain.edits.push(Edit::new(sharpening));
        state
    }

    /// The step of that state which has this setting.
    fn step_of(number: Number) -> Result<Step, String> {
        let steps = [
            Step::SensorStage,
            Step::Edit(0),
            Step::Edit(1),
            Step::Edit(2),
        ];
        let mut steps = steps
            .into_iter()
            .filter(|step| Number::of_step(&state(), *step).contains(&number));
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
                _ => number.setting().default,
            };
            assert_eq!(number.get(&state(), step, AS_SHOT), Some(expected));
            let elsewhere = if step == Step::Edit(1) { 0 } else { 1 };
            assert_eq!(number.get(&state(), Step::Edit(elsewhere), AS_SHOT), None);
            let mut state = state();
            let set = number.set(&mut state, Step::Edit(9), AS_SHOT, expected);
            assert!(set.is_none() && state == self::state());
        }
        Ok(())
    }

    #[test]
    fn test_set_changes_one_number_within_its_range() -> Result<(), Box<dyn Error>> {
        for number in Number::ALL {
            let step = step_of(number)?;
            let NumberSetting { min, max, .. } = number.setting();
            let mut state = state();
            for value in [min, max, (min + max) / 2.0] {
                number
                    .set(&mut state, step, AS_SHOT, value)
                    .ok_or("not set")?;
                for other in Number::ALL {
                    let now = other.get(&state, step_of(other)?, AS_SHOT);
                    let before = other.get(&self::state(), step_of(other)?, AS_SHOT);
                    let expected = if other == number { Some(value) } else { before };
                    assert_eq!(now, expected, "{other:?} after {number:?}");
                }
            }
            let before = state.clone();
            for value in [min - 0.01, max + 0.01, f32::NAN, f32::INFINITY] {
                assert_eq!(number.set(&mut state, step, AS_SHOT, value), None);
                assert_eq!(state, before, "{number:?}: {value}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_slider_reaches_both_ends_and_every_stop_has_a_short_text() -> Result<(), Box<dyn Error>>
    {
        for number in Number::ALL {
            let (step, mut state) = (step_of(number)?, state());
            let NumberSetting { min, max, .. } = number.setting();
            let (start, end) = number.places().into_inner();
            let mut last = None;
            let stops = (0..).map(|at| start + at as f32 * number.step());
            for place in stops.take_while(|place| *place < end).chain([end]) {
                let moved = number.move_to(&mut state, step, AS_SHOT, place);
                moved.ok_or_else(|| format!("{number:?} at {place}"))?;
                let value = number.get(&state, step, AS_SHOT).ok_or("no value")?;
                assert!(number.text(value).len() <= 5, "{number:?}: {value}");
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
            let set = number.set(&mut state, Step::SensorStage, as_shot, value);
            set.ok_or("not set")?;
            match state.sensor_stage.white_balance {
                WhiteBalanceSetting::Light(chosen) => Ok(chosen.light()),
                WhiteBalanceSetting::AsShot => Err("as shot".to_owned()),
            }
        };
        let light = |temperature, tint| Light { temperature, tint };
        let tint = set(Number::Tint, AS_SHOT, 4.0)?;
        assert_eq!(tint, light(2843.0, 4.0));
        let temperature = set(Number::Temperature, AS_SHOT, 3000.0)?;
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
        assert_eq!(Number::DetailSize.text(1.0 / 3.0), "0.33333334");
        assert_eq!(Number::Temperature.text(5243.5), "5243.5");
    }

    #[test]
    fn test_field_is_different_for_every_number() {
        let fields: std::collections::HashSet<_> = Number::ALL.map(Number::field).into();
        assert_eq!(fields.len(), Number::ALL.len());
    }
}
