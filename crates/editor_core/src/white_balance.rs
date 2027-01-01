//! White balance as the temperature and tint of the light that it makes neutral.

use crate::color::CameraColors;
use crate::error::EditError;
use crate::sensor::WhiteBalance;
use crate::setting::NumberSetting;

/// How many steps of tint there are to 1 in CIE 1960 uv.
const TINT_STEPS: f64 = 3000.0;

/// The temperatures that [`Light::from_levels`] looks between, in kelvin. Beyond them [`blackbody`] strays
/// far from the true curve.
const FOUND_TEMPERATURES: [f64; 2] = [1000.0, 40_000.0];

/// The most that one color is amplified compared with another. In the ranges of [`ChosenLight`], only colors
/// greener than any light need more with the X-E3.
const MAX_AMPLIFICATION: f64 = 100.0;

/// The color of a light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    /// The temperature of the blackbody whose color is nearest, in kelvin.
    pub temperature: f32,
    /// How far the color is from that blackbody's, in steps of 1/3000 in CIE 1960 uv. Above 0 the light
    /// is greener, and making it neutral shifts the picture toward magenta.
    pub tint: f32,
}

impl Light {
    /// The light that these levels make neutral for this camera, which can lie outside the ranges of
    /// [`ChosenLight`]. Below 1000 K and above 40,000 K it is only the nearest light between them. `None`
    /// if the levels suit no light.
    pub fn from_levels(levels: &WhiteBalance, colors: &CameraColors) -> Option<Self> {
        let recorded = [levels.red, levels.green, levels.blue].map(|level| 1.0 / f64::from(level));
        let uv = uv_from_xyz(colors.xyz_from_camera(recorded))?;
        // How far the color lies toward higher temperatures from the one at `mired`, a million divided by
        // the temperature. It is 0 where the curve is nearest.
        let ahead = |mired: f64| {
            let (at, along) = blackbody(1e6 / mired);
            dot(subtract(uv, at), along)
        };
        let [lowest, highest] = FOUND_TEMPERATURES;
        let (mut hot, mut cold) = (1e6 / highest, 1e6 / lowest);
        // Each round halves the range, so these leave less than an `f32` can tell apart.
        for _ in 0..50 {
            let middle = (hot + cold) / 2.0;
            if ahead(middle) > 0.0 {
                cold = middle;
            } else {
                hot = middle;
            }
        }
        let temperature = 2e6 / (hot + cold);
        let (at, along) = blackbody(temperature);
        Some(Self {
            temperature: temperature as f32,
            tint: (TINT_STEPS * dot(subtract(uv, at), greener(along))) as f32,
        })
    }

    /// The levels that make this light neutral for this camera.
    ///
    /// Some strong green tints at low temperatures are not the color of any light, and the camera's matrix
    /// gives less than nothing for them. No level is more than 100 times another, so they still give a
    /// picture.
    pub fn levels(self, colors: &CameraColors) -> WhiteBalance {
        let (at, along) = blackbody(f64::from(self.temperature));
        let distance = f64::from(self.tint) / TINT_STEPS;
        let [u, v] = greener(along).map(|part| distance * part);
        let recorded = colors.camera_from_xyz(xyz_from_uv([at[0] + u, at[1] + v]));
        let most = recorded.into_iter().fold(f64::MIN_POSITIVE, f64::max);
        let [red, green, blue] =
            recorded.map(|value| (most / value.max(most / MAX_AMPLIFICATION)) as f32);
        WhiteBalance { red, green, blue }
    }
}

/// A light that the user chose to make neutral.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChosenLight(Light);

impl ChosenLight {
    /// The temperature, in kelvin. The default is that of midday daylight.
    pub const TEMPERATURE: NumberSetting = NumberSetting {
        min: 2000.0,
        max: 15_000.0,
        default: 5500.0,
    };

    /// The tint, from green to magenta.
    pub const TINT: NumberSetting = NumberSetting {
        min: -100.0,
        max: 100.0,
        default: 0.0,
    };

    /// A light with this temperature and tint.
    ///
    /// # Errors
    ///
    /// When either is out of range.
    pub fn new(temperature: f32, tint: f32) -> Result<Self, EditError> {
        Ok(Self(Light {
            temperature: Self::TEMPERATURE.check(temperature)?,
            tint: Self::TINT.check(tint)?,
        }))
    }

    /// Its temperature and tint.
    pub fn light(self) -> Light {
        self.0
    }
}

impl Default for ChosenLight {
    fn default() -> Self {
        Self(Light {
            temperature: Self::TEMPERATURE.default,
            tint: Self::TINT.default,
        })
    }
}

/// The color of a blackbody of this temperature in CIE 1960 uv, and the direction, of length 1, in which it
/// changes as the temperature rises.
///
/// This is the approximation in M. Krystek, "An algorithm to calculate correlated colour temperature", Color
/// Research & Application 10(1), 1985, pages 38-40 (<https://doi.org/10.1002/col.5080100109>). From 1000 to
/// 15,000 K, each coordinate is within about 0.0001 of the true one, a third of a step of tint.
fn blackbody(temperature: f64) -> ([f64; 2], [f64; 2]) {
    let u = [
        [0.860_117_757, 1.541_182_54e-4, 1.286_412_12e-7],
        [1.0, 8.424_202_35e-4, 7.081_451_63e-7],
    ];
    let v = [
        [0.317_398_726, 4.228_062_45e-5, 4.204_816_91e-8],
        [1.0, -2.897_418_16e-5, 1.614_560_53e-7],
    ];
    // One quadratic divided by another, and its slope.
    let [(u, u_slope), (v, v_slope)] = [u, v].map(|quadratics| {
        let [(top, top_slope), (bottom, bottom_slope)] = quadratics.map(|[c0, c1, c2]| {
            (
                c0 + temperature * (c1 + temperature * c2),
                c1 + 2.0 * temperature * c2,
            )
        });
        let value = top / bottom;
        (value, (top_slope - value * bottom_slope) / bottom)
    });
    let length = (u_slope * u_slope + v_slope * v_slope).sqrt();
    ([u, v], [u_slope / length, v_slope / length])
}

/// The direction toward greener light, at right angles to the direction of rising temperature.
fn greener([u, v]: [f64; 2]) -> [f64; 2] {
    [v, -u]
}

/// The CIE 1960 uv coordinates of a color, or `None` if it has none that are finite and positive.
fn uv_from_xyz([x, y, z]: [f64; 3]) -> Option<[f64; 2]> {
    let sum = x + 15.0 * y + 3.0 * z;
    let uv = [4.0 * x / sum, 6.0 * y / sum];
    (y > 0.0 && uv.iter().all(|part| part.is_finite() && *part > 0.0)).then_some(uv)
}

/// The color with these CIE 1960 uv coordinates and a Y of 1.
fn xyz_from_uv([u, v]: [f64; 2]) -> [f64; 3] {
    [1.5 * u / v, 1.0, (2.0 - 0.5 * u) / v - 5.0]
}

/// The difference between two places.
fn subtract(one: [f64; 2], other: [f64; 2]) -> [f64; 2] {
    [one[0] - other[0], one[1] - other[1]]
}

/// How far the first vector reaches along the second, if that has length 1.
fn dot(one: [f64; 2], other: [f64; 2]) -> f64 {
    one[0] * other[0] + one[1] * other[1]
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// The XYZ of the standard light D65, which is sRGB's white.
    const D65: [f64; 3] = [0.9505, 1.0, 1.089];

    /// A made-up camera.
    fn camera() -> Result<CameraColors, crate::SensorError> {
        CameraColors::from_xyz_to_camera([[1.1, -0.5, -0.1], [-0.4, 1.2, 0.2], [-0.05, 0.15, 0.5]])
    }

    /// The levels that make a light with this XYZ neutral.
    fn levels_for(xyz: [f64; 3], colors: &CameraColors) -> WhiteBalance {
        let [red, green, blue] = colors
            .camera_from_xyz(xyz)
            .map(|value| (1.0 / value) as f32);
        WhiteBalance { red, green, blue }
    }

    fn assert_light(found: Light, temperature: f32, tint: f32) {
        let close = (found.temperature / temperature - 1.0).abs() < 1e-3
            && (found.tint - tint).abs() < 0.05;
        assert!(close, "{found:?}, not {temperature} K and {tint}");
    }

    #[test]
    fn test_blackbody_matches_plancks_law() {
        // From Planck's law and the CIE 1931 color matching functions in steps of 1 nm.
        for (temperature, expected) in [
            (1000.0, [0.448_01, 0.354_63]),
            (2000.0, [0.305_05, 0.359_07]),
            (4000.0, [0.225_11, 0.334_39]),
            (6504.0, [0.200_43, 0.310_33]),
            (10_000.0, [0.190_32, 0.293_26]),
            (15_000.0, [0.185_71, 0.282_34]),
        ] {
            let (uv, _) = blackbody(temperature);
            for (value, expected) in uv.iter().zip(expected) {
                assert!((value - expected).abs() < 1.3e-4, "{temperature}: {uv:?}");
            }
        }
    }

    #[test]
    fn test_blackbody_gives_the_direction_of_rising_temperature() {
        for temperature in [1000.0, 2000.0, 5500.0, 15_000.0, 40_000.0] {
            let (at, along) = blackbody(temperature);
            let (next, _) = blackbody(1.0001 * temperature);
            let step = subtract(next, at);
            let length = dot(step, step).sqrt();
            assert!((dot(step, along) / length - 1.0).abs() < 1e-6);
            // Greener light has a higher v.
            assert!(greener(along)[1] > 0.0);
        }
    }

    #[test]
    fn test_from_levels_finds_standard_lights() -> Result<(), Box<dyn Error>> {
        let colors = camera()?;
        let light_a = [1.0985, 1.0, 0.3558];
        for (xyz, temperature, tint) in [(D65, 6504.0, 10.0), (light_a, 2856.0, 0.0)] {
            let light = Light::from_levels(&levels_for(xyz, &colors), &colors).ok_or("no light")?;
            assert!((light.temperature - temperature).abs() < 20.0, "{light:?}");
            assert!((light.tint - tint).abs() < 0.5, "{light:?}");
        }
        Ok(())
    }

    #[test]
    fn test_levels_and_back_agree_inside_and_outside_the_range() -> Result<(), Box<dyn Error>> {
        let colors = camera()?;
        for temperature in [1500.0, 2000.0, 2900.0, 5500.0, 9000.0, 15_000.0, 30_000.0] {
            for tint in [-150.0, -100.0, -30.0, 0.0, 8.0] {
                let levels = Light { temperature, tint }.levels(&colors);
                let found = Light::from_levels(&levels, &colors).ok_or("no light")?;
                assert_light(found, temperature, tint);
            }
        }
        Ok(())
    }

    #[test]
    fn test_from_levels_gives_the_nearest_end_beyond_all_temperatures() -> Result<(), Box<dyn Error>>
    {
        let colors = camera()?;
        for (xyz, temperature) in [([2.5, 1.0, 0.01], 1000.0), ([0.9, 1.0, 2.5], 40_000.0)] {
            let light = Light::from_levels(&levels_for(xyz, &colors), &colors).ok_or("no light")?;
            assert!(
                (light.temperature / temperature - 1.0).abs() < 1e-3,
                "{light:?}"
            );
            assert!(light.tint.is_finite());
        }
        Ok(())
    }

    #[test]
    fn test_from_levels_gives_none_for_levels_of_no_light() -> Result<(), Box<dyn Error>> {
        let level = |red, green, blue| WhiteBalance { red, green, blue };
        for levels in [
            level(1e9, 1e9, 1.0),
            level(0.0, 1.0, 1.0),
            level(f32::NAN, 1.0, 1.0),
        ] {
            assert_eq!(Light::from_levels(&levels, &camera()?), None, "{levels:?}");
        }
        Ok(())
    }

    #[test]
    fn test_levels_stay_usable_where_no_light_has_the_color() -> Result<(), Box<dyn Error>> {
        // It has less than nothing of the blue this camera sees, so that color is amplified the most.
        let light = ChosenLight::new(2000.0, 100.0)?.light();
        let WhiteBalance { red, green, blue } = light.levels(&camera()?);
        let least = red.min(green);
        assert!((blue / least - 100.0).abs() < 1e-3, "{red} {green} {blue}");
        assert!(red.max(green) < 2.0);
        Ok(())
    }

    #[test]
    fn test_new_accepts_only_the_ranges() {
        assert!(ChosenLight::new(2000.0, -100.0).is_ok());
        assert!(ChosenLight::new(15_000.0, 100.0).is_ok());
        for (temperature, tint) in [
            (1999.0, 0.0),
            (15_001.0, 0.0),
            (5500.0, -100.5),
            (5500.0, 100.5),
            (f32::NAN, 0.0),
            (5500.0, f32::NAN),
        ] {
            assert!(ChosenLight::new(temperature, tint).is_err());
        }
    }
}
