//! The sensor stage: the steps from sensor values to an upright color image that edits can work on.

use std::fmt;

use crate::color::to_oklab;
use crate::demosaic::{Average, Mosaic};
use crate::error::Abandoned;
use crate::frame::Framed;
use crate::hot_pixels::{HotPixelFix, find_hot_pixels};
use crate::image::{Image, LinearCamera, Oklab};
use crate::markesteijn::markesteijn;
use crate::noise::Noise;
use crate::noise_reduction::NoiseReduction;
use crate::sensor::{Calibration, FilterLayout, SensorValues, TILE, WhiteBalance};
use crate::white_balance::ChosenLight;
use crate::workers::Workers;
use crate::x_trans;

/// The settings of the sensor stage.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SensorStage {
    /// Whether pixels that read far too bright are replaced.
    pub hot_pixel_fix: HotPixelFix,
    /// How much of the noise is removed.
    pub noise_reduction: NoiseReduction,
    /// Which light is made neutral.
    pub white_balance: WhiteBalanceSetting,
    /// How the two colors that each pixel did not record are found. `None` takes the default for the
    /// sensor's filter layout.
    pub demosaicing: Option<Demosaicing>,
}

/// How the white balance is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum WhiteBalanceSetting {
    /// The levels the camera recorded, used exactly.
    #[default]
    AsShot,
    /// The levels that make this light neutral.
    Light(ChosenLight),
}

impl WhiteBalanceSetting {
    /// The levels to use for a photo with this calibration.
    fn levels(self, calibration: &Calibration) -> WhiteBalance {
        match self {
            Self::AsShot => calibration.white_balance,
            Self::Light(chosen) => chosen.light().levels(&calibration.colors),
        }
    }

    /// How much red, green and blue are amplified in the camera colors of a photo with this calibration.
    pub(crate) fn amplification(self, calibration: &Calibration) -> [f32; 3] {
        amplification(&self.levels(calibration))
    }
}

/// A way to find the two colors that each pixel did not record. Each version of a method is one of
/// its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demosaicing {
    /// Version 1 of Markesteijn's algorithm, for sensors with the X-Trans layout.
    Markesteijn1,
}

impl Demosaicing {
    /// The default for sensors with this layout. `None` if it has no name, and so cannot be asked for.
    pub fn default_for(layout: &FilterLayout) -> Option<Self> {
        x_trans::is_x_trans(layout).then_some(Self::Markesteijn1)
    }
}

/// Something in the settings that did not suit the photo, and what was done instead. Its text is for
/// the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// This demosaicing method is for another filter layout, so the photo's default was used.
    OtherLayout(Demosaicing),
    /// These steps do not cover the photo's filter layout.
    StepsForOtherLayout(LeftOut),
    /// The photo's noise could not be measured, and these steps need to know it.
    UnknownNoise(LeftOut),
}

/// Which of the steps that compare values with the noise were left out. One warning covers both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    /// Only the hot pixel fix.
    HotPixelFix,
    /// Only noise reduction.
    NoiseReduction,
    /// The hot pixel fix and noise reduction.
    Both,
}

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HotPixelFix => "hot pixels were not fixed",
            Self::NoiseReduction => "noise reduction was left out",
            Self::Both => "hot pixels were not fixed and noise reduction was left out",
        })
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherLayout(Demosaicing::Markesteijn1) => f.write_str(
                "the demosaicing method \"markesteijn\" is only for X-Trans sensors, so the default for \
                 this photo's sensor was used",
            ),
            Self::StepsForOtherLayout(steps) => {
                write!(f, "this photo's sensor is not an X-Trans one, so {steps}")
            }
            Self::UnknownNoise(steps) => {
                write!(f, "the noise in this photo could not be measured, so {steps}")
            }
        }
    }
}

/// What the sensor stage gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Developed {
    /// The upright image, for edits to work on. Its frame is the whole photo.
    pub image: Framed,
    /// What to tell the user, in the order of the stage's steps.
    pub warnings: Vec<Warning>,
}

/// Turns sensor values into a color image with these settings. A setting that does not suit the photo
/// is replaced, with a warning.
///
/// Highlights are limited to the lowest level at which any of the camera's colors is full, so that
/// blown ones come out neutral. After that the image is brightened by the dynamic range push, so it
/// can hold values brighter than white. It is turned upright.
///
/// # Errors
///
/// When the work was abandoned.
pub fn develop(
    sensor: &SensorValues,
    settings: &SensorStage,
    workers: &Workers,
) -> Result<Developed, Abandoned> {
    let (camera, warnings) = camera_colors(sensor, settings, workers)?;
    let image = finish(
        camera,
        sensor.calibration(),
        settings.white_balance,
        workers,
    )?;
    Ok(Developed {
        image: framed(image, sensor.calibration()),
        warnings,
    })
}

/// This upright image of a photo with this calibration, which no edit has framed yet.
pub(crate) fn framed(image: Image<Oklab>, calibration: &Calibration) -> Framed {
    Framed::new(image, calibration.aspect_ratio.after(calibration.turn))
}

/// The steps of the stage up to demosaicing, with what to tell the user. No value is limited, and the image is not
/// turned yet.
pub(crate) fn camera_colors(
    sensor: &SensorValues,
    settings: &SensorStage,
    workers: &Workers,
) -> Result<(Image<LinearCamera>, Vec<Warning>), Abandoned> {
    let white_balance = settings.white_balance.levels(sensor.calibration());
    let mut warnings = Vec::new();
    let values = subtract_black(sensor, workers)?;
    let values = clean(sensor, values, settings, &mut warnings, workers)?;
    let values = balance(sensor, values, &white_balance, workers)?;
    let camera = demosaic(
        sensor,
        &values,
        &white_balance,
        settings.demosaicing,
        &mut warnings,
        workers,
    )?;
    Ok((camera, warnings))
}

/// The steps of the stage after demosaicing, for camera colors that have this white balance.
pub(crate) fn finish(
    camera: Image<LinearCamera>,
    calibration: &Calibration,
    white_balance: WhiteBalanceSetting,
    workers: &Workers,
) -> Result<Image<Oklab>, Abandoned> {
    let white_balance = white_balance.levels(calibration);
    let camera = limit_highlights(camera, &white_balance, workers)?;
    let image = calibration.colors.to_linear_srgb(camera, workers)?;
    let gain = calibration.dynamic_range_push.exp2();
    let brightened = image.map(workers, |pixel| pixel.map(|value| value * gain))?;
    to_oklab(brightened, workers)?.turned(calibration.turn, workers)
}

/// These demosaiced camera colors, which have the white balance `from`, with the white balance `to` instead. No
/// value may have been limited.
///
/// Demosaicing with the other white balance would give slightly different colors at fine edges, so this is for
/// quick previews only.
pub(crate) fn retint(
    camera: Image<LinearCamera>,
    calibration: &Calibration,
    from: WhiteBalanceSetting,
    to: WhiteBalanceSetting,
    workers: &Workers,
) -> Result<Image<LinearCamera>, Abandoned> {
    let [from, to] = [from, to].map(|setting| setting.amplification(calibration));
    let change: [f32; 3] = std::array::from_fn(|color| to[color] / from[color]);
    camera.map(workers, |pixel| {
        std::array::from_fn(|color| pixel[color] * change[color])
    })
}

/// How much to amplify red, green and blue for this white balance, where green stays as it is. It is
/// also the value of a full pixel of each color after [`balance`].
fn amplification(levels: &WhiteBalance) -> [f32; 3] {
    [levels.red, levels.green, levels.blue].map(|level| level / levels.green)
}

/// The lowest level at which one of the colors is full after [`balance`].
fn lowest_full_level(white_balance: &WhiteBalance) -> f32 {
    let [red, green, blue] = amplification(white_balance);
    red.min(green).min(blue)
}

/// These values of the crop, with what is needed to use them.
fn mosaic<'a>(sensor: &'a SensorValues, values: &'a [f32]) -> Mosaic<'a> {
    Mosaic {
        values,
        crop: sensor.crop(),
        layout: &sensor.calibration().layout,
    }
}

/// Fixes the hot pixels of these values, which have the black level subtracted, and then reduces their noise.
/// Leaves out a step that is turned off, or with a warning both of them if they do not suit the photo.
fn clean(
    sensor: &SensorValues,
    mut values: Vec<f32>,
    settings: &SensorStage,
    warnings: &mut Vec<Warning>,
    workers: &Workers,
) -> Result<Vec<f32>, Abandoned> {
    let noise_reduction = &settings.noise_reduction;
    let steps = match (
        settings.hot_pixel_fix.enabled(),
        noise_reduction.amount() > 0.0,
    ) {
        (false, false) => return Ok(values),
        (true, false) => LeftOut::HotPixelFix,
        (false, true) => LeftOut::NoiseReduction,
        (true, true) => LeftOut::Both,
    };
    let calibration = sensor.calibration();
    if !x_trans::is_x_trans(&calibration.layout) {
        warnings.push(Warning::StepsForOtherLayout(steps));
        return Ok(values);
    }
    let black_levels = calibration.black_levels.iter().flatten();
    let black = black_levels.fold(0, |highest, black| highest.max(*black));
    let full = f32::from(calibration.white_level - black);
    // Patent condition (ADR-0101): when the noise cannot be measured the steps are left out. ISO or gain never
    // stands in for it.
    let Some(noise) = Noise::measure(&mosaic(sensor, &values), full, workers)? else {
        warnings.push(Warning::UnknownNoise(steps));
        return Ok(values);
    };
    if settings.hot_pixel_fix.enabled() {
        // All are found before any is replaced, so that none is judged by a value already changed.
        for hot in find_hot_pixels(&mosaic(sensor, &values), &noise, workers)? {
            values[hot.at] = hot.value;
        }
    }
    if noise_reduction.amount() > 0.0 {
        values = noise_reduction.apply(&mosaic(sensor, &values), &noise, workers)?;
    }
    Ok(values)
}

/// Finds the missing colors of these balanced values with this method, or with the default for the filter
/// layout if there is none or it does not suit the layout.
fn demosaic(
    sensor: &SensorValues,
    values: &[f32],
    white_balance: &WhiteBalance,
    method: Option<Demosaicing>,
    warnings: &mut Vec<Warning>,
    workers: &Workers,
) -> Result<Image<LinearCamera>, Abandoned> {
    let calibration = sensor.calibration();
    let mosaic = mosaic(sensor, values);
    // For the algorithm, 1 is where the first of the three colors is full.
    let full = lowest_full_level(white_balance);
    let to_xyz = calibration.colors.to_xyz();
    let to_xyz = to_xyz.map(|row| row.map(|number| number / full));
    // Markesteijn's algorithm is the default wherever it works, and so far the only method to ask for.
    let pixels = match markesteijn(&mosaic, &to_xyz, workers)? {
        Some(pixels) => pixels,
        None => {
            warnings.extend(method.map(Warning::OtherLayout));
            Average::new(mosaic.layout).all(&mosaic, workers)?
        }
    };
    Ok(Image::from_complete_rows(mosaic.crop.width, pixels))
}

/// The values inside the crop with the black level subtracted, in the units that the camera recorded. Noise
/// can be below zero.
fn subtract_black(sensor: &SensorValues, workers: &Workers) -> Result<Vec<f32>, Abandoned> {
    let black_levels = &sensor.calibration().black_levels;
    let crop = sensor.crop();
    let mut levels = vec![0.0; crop.width * crop.height];
    workers.share_rows(&mut levels, crop.width, |first, rows| {
        for (row, levels) in (crop.top + first..).zip(rows.chunks_exact_mut(crop.width)) {
            let values = &sensor.values()[row * sensor.width() + crop.left..];
            for ((column, value), level) in (crop.left..).zip(values).zip(levels) {
                *level = f32::from(*value) - f32::from(black_levels[row % TILE][column % TILE]);
            }
        }
    })?;
    Ok(levels)
}

/// Scales values that have the black level subtracted so that a full green pixel is 1, and applies the white
/// balance. Values are not limited: full red and blue pixels are usually above 1.
fn balance(
    sensor: &SensorValues,
    mut values: Vec<f32>,
    white_balance: &WhiteBalance,
    workers: &Workers,
) -> Result<Vec<f32>, Abandoned> {
    let calibration = sensor.calibration();
    let crop = sensor.crop();
    let amplify = amplification(white_balance);
    let white = f32::from(calibration.white_level);
    // The scale of each pixel of a tile that starts at the crop's corner.
    let tile: [[f32; TILE]; TILE] = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let (row, column) = (crop.top + row, crop.left + column);
            let black = f32::from(calibration.black_levels[row % TILE][column % TILE]);
            amplify[calibration.layout.color(row, column) as usize] / (white - black)
        })
    });
    workers.share_rows(&mut values, crop.width, |first, rows| {
        for (row, values) in (first..).zip(rows.chunks_exact_mut(crop.width)) {
            for (column, value) in values.iter_mut().enumerate() {
                *value *= tile[row % TILE][column % TILE];
            }
        }
    })?;
    Ok(values)
}

/// Limits every color to the lowest level at which one of them is full. Above that the true color is
/// not known, and what the others recorded on their own would tint the highlights.
fn limit_highlights(
    image: Image<LinearCamera>,
    white_balance: &WhiteBalance,
    workers: &Workers,
) -> Result<Image<LinearCamera>, Abandoned> {
    let limit = lowest_full_level(white_balance);
    image.map(workers, |pixel| pixel.map(|value| value.min(limit)))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::color::srgb_from_oklab;
    use crate::noise::tests::record;
    use crate::sensor::tests::calibration;
    use crate::sensor::{Crop, FilterColor, FilterLayout, Turn};

    const CROP: Crop = Crop {
        top: 4,
        left: 5,
        width: 8,
        height: 7,
    };

    /// Develops with the default settings.
    fn develop(sensor: &SensorValues) -> Result<Image<Oklab>, Abandoned> {
        Ok(develop_with(sensor, &SensorStage::default())?.image.image)
    }

    /// Develops with these settings.
    fn develop_with(sensor: &SensorValues, settings: &SensorStage) -> Result<Developed, Abandoned> {
        super::develop(sensor, settings, &Workers::all())
    }

    /// A sensor where each filter color recorded one value everywhere, and 0 outside the crop.
    fn sensor(
        calibration: Calibration,
        [red, green, blue]: [u16; 3],
    ) -> Result<SensorValues, crate::SensorError> {
        let width = 15;
        let values = (0..width * 13)
            .map(|at| {
                let (row, column) = (at / width, at % width);
                let inside = (CROP.top..CROP.top + CROP.height).contains(&row)
                    && (CROP.left..CROP.left + CROP.width).contains(&column);
                let color = calibration.layout.color(row, column) as usize;
                if inside { [red, green, blue][color] } else { 0 }
            })
            .collect();
        SensorValues::new(values, width, CROP, calibration)
    }

    /// Checks that every pixel is this linear sRGB color.
    fn assert_all(image: &Image<Oklab>, expected: [f32; 3]) {
        assert_eq!((image.width(), image.height()), (CROP.width, CROP.height));
        for pixel in image.pixels() {
            let pixel = srgb_from_oklab(*pixel);
            for (value, expected) in pixel.iter().zip(expected) {
                assert!((value - expected).abs() < 1e-3, "{pixel:?}, not {expected}");
            }
        }
    }

    #[test]
    fn test_develop_makes_the_cameras_white_neutral() -> Result<(), Box<dyn Error>> {
        // Above black, 2400 green is 0.3 of 8000. Red needs 1.5 times less and blue 3 times less.
        let image = develop(&sensor(calibration()?, [2600, 3400, 1800])?)?;
        assert_all(&image, [0.3; 3]);
        Ok(())
    }

    #[test]
    fn test_develop_keeps_colors_apart() -> Result<(), Box<dyn Error>> {
        let image = develop(&sensor(calibration()?, [5000, 1800, 1000])?)?;
        assert_all(&image, [0.75, 0.1, 0.0]);
        Ok(())
    }

    #[test]
    fn test_develop_applies_the_dynamic_range_push_and_keeps_highlights()
    -> Result<(), Box<dyn Error>> {
        let calibration = Calibration {
            dynamic_range_push: 2.0,
            ..calibration()?
        };
        assert_all(
            &develop(&sensor(calibration, [2600, 3400, 1800])?)?,
            [1.2; 3],
        );
        Ok(())
    }

    #[test]
    fn test_develop_makes_blown_highlights_white() -> Result<(), Box<dyn Error>> {
        assert_all(&develop(&sensor(calibration()?, [9000; 3])?)?, [1.0; 3]);
        Ok(())
    }

    #[test]
    fn test_develop_makes_blown_highlights_neutral_whichever_color_is_full_first()
    -> Result<(), Box<dyn Error>> {
        let level = |red, blue| WhiteBalance {
            red,
            green: 200.0,
            blue,
        };
        for (white_balance, limit) in [
            (level(100.0, 600.0), 0.5),
            (level(600.0, 50.0), 0.25),
            (level(300.0, 600.0), 1.0),
        ] {
            let calibration = Calibration {
                white_balance,
                ..calibration()?
            };
            let image = develop(&sensor(calibration, [9000; 3])?)?;
            assert_all(&image, [limit; 3]);
        }
        Ok(())
    }

    /// The Oklab color of an even gray, developed with this white balance.
    fn gray(white_balance: WhiteBalanceSetting) -> Result<[f32; 3], Box<dyn Error>> {
        let settings = SensorStage {
            white_balance,
            ..SensorStage::default()
        };
        let sensor = sensor(calibration()?, [2000; 3])?;
        let image = develop_with(&sensor, &settings)?.image.image;
        Ok(*image.pixels().first().ok_or("no pixels")?)
    }

    /// A setting for this light.
    fn light(temperature: f32, tint: f32) -> Result<WhiteBalanceSetting, crate::EditError> {
        ChosenLight::new(temperature, tint).map(WhiteBalanceSetting::Light)
    }

    #[test]
    fn test_develop_at_a_higher_temperature_is_warmer() -> Result<(), Box<dyn Error>> {
        let mut before = gray(light(2500.0, 0.0)?)?;
        for temperature in [3500.0, 5500.0, 8000.0, 15_000.0] {
            let after = gray(light(temperature, 0.0)?)?;
            // Toward yellow.
            assert!(after[2] > before[2] + 0.01, "{temperature}: {after:?}");
            before = after;
        }
        Ok(())
    }

    #[test]
    fn test_retint_gives_what_another_white_balance_does_in_even_areas()
    -> Result<(), Box<dyn Error>> {
        // Ordinary, and with blown highlights.
        for values in [[2000, 2500, 1700], [9000; 3], [9000, 9000, 1200]] {
            let sensor = sensor(calibration()?, values)?;
            let calibration = sensor.calibration();
            let as_shot = SensorStage::default();
            for to in [
                light(2500.0, 30.0)?,
                light(9000.0, -40.0)?,
                as_shot.white_balance,
            ] {
                let workers = Workers::all();
                let (camera, _) = camera_colors(&sensor, &as_shot, &workers)?;
                let camera = retint(camera, calibration, as_shot.white_balance, to, &workers)?;
                let quick = finish(camera, calibration, to, &workers)?;
                let exact = SensorStage {
                    white_balance: to,
                    ..as_shot
                };
                let exact = develop_with(&sensor, &exact)?.image.image;
                for (quick, exact) in quick.pixels().iter().zip(exact.pixels()) {
                    for (quick, exact) in quick.iter().zip(exact) {
                        assert!((quick - exact).abs() < 1e-4, "{to:?}: {quick}, not {exact}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_develop_with_a_higher_tint_is_more_magenta() -> Result<(), Box<dyn Error>> {
        let mut before = gray(light(5500.0, -100.0)?)?;
        for tint in [-50.0, 0.0, 50.0, 100.0] {
            let after = gray(light(5500.0, tint)?)?;
            // Away from green.
            assert!(after[1] > before[1] + 0.01, "{tint}: {after:?}");
            before = after;
        }
        Ok(())
    }

    #[test]
    fn test_develop_makes_blown_highlights_neutral_at_2000_k() -> Result<(), Box<dyn Error>> {
        let calibration = calibration()?;
        let settings = SensorStage {
            white_balance: light(2000.0, 0.0)?,
            ..SensorStage::default()
        };
        let levels = settings.white_balance.levels(&calibration);
        let limit = levels.red / levels.green;
        assert!(limit < 0.9, "{limit}");
        let image = develop_with(&sensor(calibration, [9000; 3])?, &settings)?
            .image
            .image;
        assert_all(&image, [limit; 3]);
        Ok(())
    }

    #[test]
    fn test_levels_as_shot_are_exactly_the_cameras() -> Result<(), Box<dyn Error>> {
        // By way of a temperature and tint, the second could not come out 1e9 times as strong.
        for (red, green, blue) in [(349.0, 302.0, 1000.1), (1.0, 1e9, 1.0)] {
            let white_balance = WhiteBalance { red, green, blue };
            let calibration = Calibration {
                white_balance,
                ..calibration()?
            };
            let levels = WhiteBalanceSetting::default().levels(&calibration);
            assert_eq!(levels, white_balance);
        }
        Ok(())
    }

    #[test]
    fn test_develop_turns_the_photo_upright() -> Result<(), Box<dyn Error>> {
        let flat = sensor(calibration()?, [0; 3])?;
        // Different everywhere, so that any pixel out of place shows.
        let values: Vec<u16> = (0..flat.values().len())
            .map(|at| 1000 + 37 * at as u16)
            .collect();
        let developed = |turn| -> Result<Image<Oklab>, Box<dyn Error>> {
            let calibration = Calibration {
                turn,
                ..*flat.calibration()
            };
            let sensor = SensorValues::new(values.clone(), flat.width(), CROP, calibration)?;
            Ok(develop(&sensor)?)
        };
        let lying = developed(Turn::None)?;
        for turn in [Turn::Clockwise, Turn::Half, Turn::Counterclockwise] {
            assert_eq!(
                developed(turn)?,
                lying.clone().turned(turn, &Workers::all())?,
                "{turn:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_develop_warns_about_a_method_for_another_layout() -> Result<(), Box<dyn Error>> {
        let colors = [FilterColor::Red, FilterColor::Green, FilterColor::Blue];
        let diagonal = std::array::from_fn(|r| std::array::from_fn(|c| colors[(r + c) % 3]));
        let other = Calibration {
            layout: FilterLayout::new(diagonal)?,
            ..calibration()?
        };
        let default = without_hot_pixel_fix()?;
        let chosen = SensorStage {
            demosaicing: Some(Demosaicing::Markesteijn1),
            ..default
        };
        for (calibration, warnings) in [
            (calibration()?, vec![]),
            (other, vec![Warning::OtherLayout(Demosaicing::Markesteijn1)]),
        ] {
            let sensor = sensor(calibration, [5000, 1800, 1000])?;
            let developed = develop_with(&sensor, &chosen)?;
            assert_eq!(developed.warnings, warnings);
            let default = develop_with(&sensor, &default)?;
            assert_eq!(default.warnings, []);
            assert_eq!(developed.image, default.image);
            assert_all(&developed.image.image, [0.75, 0.1, 0.0]);
        }
        Ok(())
    }

    /// A sensor with two even grays, which are noisy or not, large enough to measure the noise of.
    fn grays(noisy: bool) -> Result<SensorValues, Box<dyn Error>> {
        let crop = Crop {
            top: 2,
            left: 3,
            width: 400,
            height: 600,
        };
        let noise = if noisy { [1.0, 30.0] } else { [0.0; 2] };
        let whole = Crop {
            top: 0,
            left: 0,
            width: 405,
            height: 605,
        };
        let calibration = calibration()?;
        let values = record(whole, &calibration.layout, noise, |row, _, color| {
            let gray = [800.0, 1200.0, 400.0][color];
            1000.0 + if row < 300 { gray } else { gray / 4.0 }
        });
        let values = values.iter().map(|value| *value as u16).collect();
        Ok(SensorValues::new(values, whole.width, crop, calibration)?)
    }

    /// The default settings, with the hot pixel fix turned off.
    fn without_hot_pixel_fix() -> Result<SensorStage, crate::EditError> {
        Ok(SensorStage {
            hot_pixel_fix: HotPixelFix::new(1, false)?,
            ..SensorStage::default()
        })
    }

    /// Settings with this amount of noise reduction, and no hot pixel fix.
    fn reduced(amount: f32) -> Result<SensorStage, crate::EditError> {
        Ok(SensorStage {
            noise_reduction: NoiseReduction::new(1, amount)?,
            ..without_hot_pixel_fix()?
        })
    }

    #[test]
    fn test_clean_with_both_steps_off_leaves_every_value_as_it_was() -> Result<(), Box<dyn Error>> {
        for noisy in [true, false] {
            let sensor = with_hot_pixel(grays(noisy)?)?;
            let values = subtract_black(&sensor, &Workers::all())?;
            let mut warnings = Vec::new();
            let after = clean(
                &sensor,
                values.clone(),
                &reduced(0.0)?,
                &mut warnings,
                &Workers::all(),
            )?;
            assert!(after == values);
            // Not even when the noise cannot be measured.
            assert_eq!(warnings, []);
        }
        Ok(())
    }

    #[test]
    fn test_develop_reduces_noise() -> Result<(), Box<dyn Error>> {
        let sensor = grays(true)?;
        // How much the lightness differs from one pixel to the next.
        let roughness = |amount| -> Result<f32, Box<dyn Error>> {
            let developed = develop_with(&sensor, &reduced(amount)?)?;
            assert_eq!(developed.warnings, []);
            let pixels = developed.image.image.pixels();
            Ok(pixels.windows(2).map(|p| (p[0][0] - p[1][0]).abs()).sum())
        };
        let (none, half, whole) = (roughness(0.0)?, roughness(0.5)?, roughness(1.0)?);
        assert!(half < 0.8 * none, "{half}, {none}");
        assert!(whole < 0.4 * none, "{whole}, {none}");
        Ok(())
    }

    /// Where [`with_hot_pixel`] puts one in the image.
    const HOT: usize = 200 * 400 + 200;

    /// The same sensor values, with one that is far too bright.
    fn with_hot_pixel(sensor: SensorValues) -> Result<SensorValues, crate::SensorError> {
        let crop = sensor.crop();
        let (row, column) = (HOT / crop.width, HOT % crop.width);
        let mut values = sensor.values().to_vec();
        values[(crop.top + row) * sensor.width() + crop.left + column] = 8000;
        SensorValues::new(values, sensor.width(), crop, *sensor.calibration())
    }

    #[test]
    fn test_clean_replaces_only_the_hot_pixel() -> Result<(), Box<dyn Error>> {
        let sensor = with_hot_pixel(grays(true)?)?;
        let before = subtract_black(&sensor, &Workers::all())?;
        let mut warnings = Vec::new();
        let after = clean(
            &sensor,
            before.clone(),
            &SensorStage::default(),
            &mut warnings,
            &Workers::all(),
        )?;
        assert_eq!(warnings, []);
        let changed: Vec<usize> = (0..before.len())
            .filter(|at| before[*at] != after[*at])
            .collect();
        assert_eq!(changed, [HOT]);
        assert!(after[HOT] < 1500.0, "{}", after[HOT]);
        Ok(())
    }

    #[test]
    fn test_clean_reduces_the_noise_of_what_the_hot_pixel_fix_gives() -> Result<(), Box<dyn Error>>
    {
        let sensor = with_hot_pixel(grays(true)?)?;
        let values = subtract_black(&sensor, &Workers::all())?;
        let mut warnings = Vec::new();
        let fixed = clean(
            &sensor,
            values.clone(),
            &SensorStage::default(),
            &mut warnings,
            &Workers::all(),
        )?;
        let both = SensorStage {
            hot_pixel_fix: HotPixelFix::default(),
            ..reduced(1.0)?
        };
        let cleaned = clean(
            &sensor,
            values.clone(),
            &both,
            &mut warnings,
            &Workers::all(),
        )?;
        assert_eq!(warnings, []);
        // The noise is that of the values before either step.
        let noise = Noise::measure(&mosaic(&sensor, &values), 8000.0, &Workers::all())?
            .ok_or("not measured")?;
        let expected =
            both.noise_reduction
                .apply(&mosaic(&sensor, &fixed), &noise, &Workers::all())?;
        assert!(cleaned == expected);
        Ok(())
    }

    /// Settings that leave each step on, and the steps that are on.
    fn steps() -> Result<[(SensorStage, LeftOut); 3], crate::EditError> {
        let both = SensorStage {
            hot_pixel_fix: HotPixelFix::default(),
            ..reduced(1.0)?
        };
        Ok([
            (SensorStage::default(), LeftOut::HotPixelFix),
            (reduced(0.1)?, LeftOut::NoiseReduction),
            (both, LeftOut::Both),
        ])
    }

    #[test]
    fn test_develop_without_measurable_noise_warns_once_and_goes_on() -> Result<(), Box<dyn Error>>
    {
        let sensor = with_hot_pixel(grays(false)?)?;
        let plain = develop_with(&sensor, &reduced(0.0)?)?;
        assert_eq!(plain.warnings, []);
        for (settings, left_out) in steps()? {
            let developed = develop_with(&sensor, &settings)?;
            assert_eq!(developed.warnings, [Warning::UnknownNoise(left_out)]);
            assert_eq!(developed.image, plain.image);
        }
        Ok(())
    }

    #[test]
    fn test_develop_leaves_steps_out_for_other_layouts() -> Result<(), Box<dyn Error>> {
        let colors = [FilterColor::Red, FilterColor::Green, FilterColor::Blue];
        let diagonal = std::array::from_fn(|r| std::array::from_fn(|c| colors[(r + c) % 3]));
        let calibration = Calibration {
            layout: FilterLayout::new(diagonal)?,
            ..calibration()?
        };
        let sensor = sensor(calibration, [5000, 1800, 1000])?;
        let plain = develop_with(&sensor, &reduced(0.0)?)?;
        assert_eq!(plain.warnings, []);
        for (settings, left_out) in steps()? {
            let developed = develop_with(&sensor, &settings)?;
            let expected = [Warning::StepsForOtherLayout(left_out)];
            assert_eq!(developed.warnings, expected);
            assert_eq!(developed.image, plain.image);
        }
        Ok(())
    }

    #[test]
    fn test_warning_names_every_step_left_out() {
        let text = |steps| Warning::UnknownNoise(steps).to_string();
        let start = "the noise in this photo could not be measured, so";
        assert_eq!(
            text(LeftOut::HotPixelFix),
            format!("{start} hot pixels were not fixed")
        );
        assert_eq!(
            text(LeftOut::NoiseReduction),
            format!("{start} noise reduction was left out")
        );
        assert_eq!(
            text(LeftOut::Both),
            format!("{start} hot pixels were not fixed and noise reduction was left out")
        );
        assert_eq!(
            Warning::StepsForOtherLayout(LeftOut::HotPixelFix).to_string(),
            "this photo's sensor is not an X-Trans one, so hot pixels were not fixed"
        );
    }

    #[test]
    fn test_balance_uses_the_black_level_of_each_pixel() -> Result<(), Box<dyn Error>> {
        let mut calibration = calibration()?;
        calibration.black_levels[4][5] = 2600;
        let sensor = sensor(calibration, [2600; 3])?;
        let balanced = balance(
            &sensor,
            subtract_black(&sensor, &Workers::all())?,
            &calibration.white_balance,
            &Workers::all(),
        )?;
        assert_eq!(balanced[0], 0.0);
        assert!(balanced[1..6].iter().all(|value| *value > 0.1));
        Ok(())
    }
}
