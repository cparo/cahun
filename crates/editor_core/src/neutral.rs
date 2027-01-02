//! The white balance picker: finding the light that makes a place in a photo neutral.

use crate::color::CameraColors;
use crate::error::PickError;
use crate::sensor::WhiteBalance;
use crate::white_balance::{ChosenLight, Light};

/// How many pixels the place reaches from the one that the user picked, to each side.
pub(crate) const REACH: usize = 12;

/// Where a color counts as blown out, as a share of the level at which it is full. Above that the sensor recorded
/// less light than there was, and the average would come out tinted.
const BLOWN: f32 = 0.95;

/// The least of each color that tells a light, as the same share. Below it, a small error in the black level
/// counts for too much.
const DARK: f64 = 0.001;

/// If even the brightest color is below this, the place is dark, and not only without one of the colors.
const BRIGHTEST_IN_THE_DARK: f64 = 0.02;

/// How far the brightest color of the place may be above the darkest once it is neutral.
const NEUTRAL: f64 = 1.01;

/// The light that makes these pixels neutral on average. They are camera colors without white balance, and 1 is where
/// each color is full. Blown-out pixels are left out.
///
/// The temperature is a whole number, and the tint has one decimal.
///
/// # Errors
///
/// When most of the pixels are blown out, they are too dark, or no light that can be chosen makes them neutral.
pub(crate) fn neutral_light(
    pixels: impl Iterator<Item = [f32; 3]>,
    colors: &CameraColors,
) -> Result<ChosenLight, PickError> {
    let (mut all, mut used) = (0_usize, 0_usize);
    let mut sum = [0.0; 3];
    for pixel in pixels {
        all += 1;
        if pixel.iter().all(|value| *value < BLOWN) {
            used += 1;
            for (sum, value) in sum.iter_mut().zip(pixel) {
                *sum += f64::from(value);
            }
        }
    }
    if 2 * used < all {
        return Err(PickError::BlownOut);
    }
    let mean = sum.map(|sum| sum / used as f64);
    let most = mean.into_iter().fold(f64::MIN, f64::max);
    if !mean.iter().all(|value| *value >= DARK) {
        return Err(if most < BRIGHTEST_IN_THE_DARK {
            PickError::Dark
        } else {
            PickError::NoLight
        });
    }
    let [red, green, blue] = mean.map(|value| (most / value) as f32);
    let found = Light::from_levels(&WhiteBalance { red, green, blue }, colors);
    let found = found.ok_or(PickError::NoLight)?;
    let temperature = found.temperature.round();
    let tint = (10.0 * found.tint).round() / 10.0;
    let light = ChosenLight::new(temperature, tint).map_err(|_| PickError::NoLight)?;
    // Where no level can be as high as it would have to be (ADR-0117), the numbers do not lead back to the color.
    let levels = light.light().levels(colors);
    let levels = [levels.red, levels.green, levels.blue];
    let balanced = [0, 1, 2].map(|color| mean[color] * f64::from(levels[color]));
    let least = balanced.into_iter().fold(f64::MAX, f64::min);
    let most = balanced.into_iter().fold(f64::MIN, f64::max);
    if most > NEUTRAL * least {
        return Err(PickError::NoLight);
    }
    Ok(light)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// A made-up camera.
    fn camera() -> Result<CameraColors, crate::SensorError> {
        CameraColors::from_xyz_to_camera([[1.1, -0.5, -0.1], [-0.4, 1.2, 0.2], [-0.05, 0.15, 0.5]])
    }

    /// What the camera records of a gray in this light, where the brightest color gets this far toward full.
    fn gray(temperature: f32, tint: f32, brightest: f32) -> Result<[f32; 3], crate::SensorError> {
        let levels = Light { temperature, tint }.levels(&camera()?);
        // The brightest color has a level of 1.
        Ok([levels.red, levels.green, levels.blue].map(|level| brightest / level))
    }

    fn pick(pixels: &[[f32; 3]]) -> Result<Result<ChosenLight, PickError>, crate::SensorError> {
        Ok(neutral_light(pixels.iter().copied(), &camera()?))
    }

    #[test]
    fn test_neutral_light_finds_the_light_of_a_gray() -> Result<(), Box<dyn Error>> {
        for (temperature, tint) in [
            (2000.0, 0.0),
            (2850.0, -12.5),
            (5500.0, 8.0),
            (15_000.0, -100.0),
        ] {
            for brightest in [0.94, 0.3, 0.03] {
                let light = pick(&[gray(temperature, tint, brightest)?; 9])??.light();
                let error = (light.temperature / temperature - 1.0).abs();
                assert!(error < 1e-3, "{light:?}, not {temperature}");
                assert!((light.tint - tint).abs() < 0.11, "{light:?}, not {tint}");
                assert_eq!(light.temperature.fract(), 0.0);
            }
        }
        Ok(())
    }

    #[test]
    fn test_neutral_light_leaves_out_blown_pixels_unless_most_are() -> Result<(), Box<dyn Error>> {
        let gray = gray(5500.0, 8.0, 0.5)?;
        let only = pick(&[gray; 50])??;
        // One color is full in some, and all of them in others.
        let mut pixels = vec![gray; 50];
        pixels.extend([[0.6, 1.0, 0.4]; 30]);
        pixels.extend([[1.0; 3]; 20]);
        assert_eq!(pick(&pixels)??, only);
        pixels.push([1.0; 3]);
        assert_eq!(pick(&pixels)?, Err(PickError::BlownOut));
        Ok(())
    }

    #[test]
    fn test_neutral_light_averages_noise_below_zero() -> Result<(), Box<dyn Error>> {
        let gray = gray(5500.0, 0.0, 0.02)?;
        let noisy = [0.05, -0.05].map(|noise| gray.map(|value| value + noise));
        let (found, expected) = (pick(&noisy)??.light(), pick(&[gray])??.light());
        assert!((found.temperature - expected.temperature).abs() <= 1.0);
        Ok(())
    }

    #[test]
    fn test_neutral_light_refuses_places_that_tell_no_light() -> Result<(), Box<dyn Error>> {
        for (pixel, expected) in [
            ([0.0; 3], PickError::Dark),
            (gray(5500.0, 0.0, 0.0011)?, PickError::Dark),
            ([-0.001, 0.0005, 0.0], PickError::Dark),
            ([f32::NAN; 3], PickError::BlownOut),
            // Strong colors: one is missing, or the light would lie outside the ranges.
            ([0.5, 0.1, 0.0], PickError::NoLight),
            ([0.05, 0.6, 0.05], PickError::NoLight),
            ([0.6, 0.05, 0.6], PickError::NoLight),
            (gray(1900.0, 0.0, 0.5)?, PickError::NoLight),
            (gray(17_000.0, 0.0, 0.5)?, PickError::NoLight),
            (gray(5500.0, 101.0, 0.5)?, PickError::NoLight),
        ] {
            assert_eq!(pick(&[pixel])?, Err(expected), "{pixel:?}");
        }
        Ok(())
    }

    #[test]
    fn test_neutral_light_refuses_what_the_limit_on_levels_changes() -> Result<(), Box<dyn Error>> {
        // At 2000 K and a tint of 100 no light has the color, and blue is amplified the most that it can be.
        for blue in [0.001, 0.0015, 0.002, 0.004] {
            let [red, green, _] = gray(2000.0, 100.0, 0.9)?;
            match pick(&[[red, green, blue]])? {
                Err(error) => assert_eq!(error, PickError::NoLight),
                Ok(light) => {
                    let levels = light.light().levels(&camera()?);
                    assert!((levels.blue * blue / 0.9 - 1.0).abs() < 0.011, "{light:?}");
                }
            }
        }
        Ok(())
    }
}
