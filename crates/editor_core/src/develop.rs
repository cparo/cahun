//! The sensor stage: the steps from sensor values to an upright color image that edits can work on.

use std::fmt;

use crate::color::to_oklab;
use crate::demosaic::{Average, Mosaic};
use crate::image::{Image, LinearCamera, Oklab};
use crate::markesteijn::markesteijn;
use crate::sensor::{SensorValues, TILE, WhiteBalance};

/// The settings of the sensor stage.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SensorStage {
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
}

/// A way to find the two colors that each pixel did not record. Each version of a method is one of
/// its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demosaicing {
    /// Version 1 of Markesteijn's algorithm, for sensors with the X-Trans layout.
    Markesteijn1,
}

/// Something in the settings that did not suit the photo, and what was done instead. Its text is for
/// the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// This demosaicing method is for another filter layout, so the photo's default was used.
    OtherLayout(Demosaicing),
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherLayout(Demosaicing::Markesteijn1) => f.write_str(
                "the demosaicing method \"markesteijn\" is only for X-Trans sensors, so the default for \
                 this photo's sensor was used",
            ),
        }
    }
}

/// What the sensor stage gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Developed {
    /// The upright image, for edits to work on.
    pub image: Image<Oklab>,
    /// What to tell the user, in the order of the stage's steps.
    pub warnings: Vec<Warning>,
}

/// Turns sensor values into a color image with these settings. A setting that does not suit the photo
/// is replaced, with a warning.
///
/// Highlights are limited to the lowest level at which any of the camera's colors is full, so that
/// blown ones come out neutral. After that the image is brightened by the dynamic range push, so it
/// can hold values brighter than white. It is turned upright.
pub fn develop(sensor: &SensorValues, settings: &SensorStage) -> Developed {
    let calibration = sensor.calibration();
    let white_balance = match settings.white_balance {
        WhiteBalanceSetting::AsShot => calibration.white_balance,
    };
    let mut warnings = Vec::new();
    let camera = demosaic(sensor, &white_balance, settings.demosaicing, &mut warnings);
    let camera = limit_highlights(camera, &white_balance);
    let image = calibration.colors.to_linear_srgb(camera);
    let gain = calibration.dynamic_range_push.exp2();
    let brightened = image.map(|pixel| pixel.map(|value| value * gain));
    Developed {
        image: to_oklab(brightened).turned(calibration.turn),
        warnings,
    }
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

/// Balances the sensor values, then finds the missing colors with this method, or with the default for
/// the filter layout if there is none or it does not suit the layout.
fn demosaic(
    sensor: &SensorValues,
    white_balance: &WhiteBalance,
    method: Option<Demosaicing>,
    warnings: &mut Vec<Warning>,
) -> Image<LinearCamera> {
    let calibration = sensor.calibration();
    let mosaic = Mosaic {
        values: &balance(sensor, white_balance),
        crop: sensor.crop(),
        layout: &calibration.layout,
    };
    // For the algorithm, 1 is where the first of the three colors is full.
    let full = lowest_full_level(white_balance);
    let to_xyz = calibration.colors.to_xyz();
    let to_xyz = to_xyz.map(|row| row.map(|number| number / full));
    // Markesteijn's algorithm is the default wherever it works, and so far the only method to ask for.
    let pixels = markesteijn(&mosaic, &to_xyz).unwrap_or_else(|| {
        warnings.extend(method.map(Warning::OtherLayout));
        Average::new(mosaic.layout).all(&mosaic)
    });
    Image::from_complete_rows(mosaic.crop.width, pixels)
}

/// The values inside the crop with the black level subtracted, scaled so that a full green pixel is
/// 1, and with the white balance applied. Values are not limited: noise can be below zero, and full
/// red and blue pixels are usually above 1.
fn balance(sensor: &SensorValues, white_balance: &WhiteBalance) -> Vec<f32> {
    let calibration = sensor.calibration();
    let crop = sensor.crop();
    let amplify = amplification(white_balance);
    let white = f32::from(calibration.white_level);
    // The black level and the scale of each pixel of the tile.
    let tile: [[(f32, f32); TILE]; TILE] = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let black = f32::from(calibration.black_levels[row][column]);
            let color = calibration.layout.color(row, column) as usize;
            (black, amplify[color] / (white - black))
        })
    });
    let mut balanced = Vec::with_capacity(crop.width * crop.height);
    let rows = sensor.values().chunks_exact(sensor.width()).enumerate();
    for (row, values) in rows.skip(crop.top).take(crop.height) {
        let values = values.iter().enumerate();
        balanced.extend(
            values
                .skip(crop.left)
                .take(crop.width)
                .map(|(column, value)| {
                    let (black, scale) = tile[row % TILE][column % TILE];
                    (f32::from(*value) - black) * scale
                }),
        );
    }
    balanced
}

/// Limits every color to the lowest level at which one of them is full. Above that the true color is
/// not known, and what the others recorded on their own would tint the highlights.
fn limit_highlights(
    image: Image<LinearCamera>,
    white_balance: &WhiteBalance,
) -> Image<LinearCamera> {
    let limit = lowest_full_level(white_balance);
    image.map(|pixel| pixel.map(|value| value.min(limit)))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::color::srgb_from_oklab;
    use crate::sensor::tests::calibration;
    use crate::sensor::{Calibration, Crop, FilterColor, FilterLayout, Turn};

    const CROP: Crop = Crop {
        top: 4,
        left: 5,
        width: 8,
        height: 7,
    };

    /// Develops with the default settings.
    fn develop(sensor: &SensorValues) -> Image<Oklab> {
        super::develop(sensor, &SensorStage::default()).image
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
        let image = develop(&sensor(calibration()?, [2600, 3400, 1800])?);
        assert_all(&image, [0.3; 3]);
        Ok(())
    }

    #[test]
    fn test_develop_keeps_colors_apart() -> Result<(), Box<dyn Error>> {
        let image = develop(&sensor(calibration()?, [5000, 1800, 1000])?);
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
            &develop(&sensor(calibration, [2600, 3400, 1800])?),
            [1.2; 3],
        );
        Ok(())
    }

    #[test]
    fn test_develop_makes_blown_highlights_white() -> Result<(), Box<dyn Error>> {
        assert_all(&develop(&sensor(calibration()?, [9000; 3])?), [1.0; 3]);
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
            let image = develop(&sensor(calibration, [9000; 3])?);
            assert_all(&image, [limit; 3]);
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
        let developed = |turn| {
            let calibration = Calibration {
                turn,
                ..*flat.calibration()
            };
            SensorValues::new(values.clone(), flat.width(), CROP, calibration)
                .map(|sensor| develop(&sensor))
        };
        let lying = developed(Turn::None)?;
        for turn in [Turn::Clockwise, Turn::Half, Turn::Counterclockwise] {
            assert_eq!(developed(turn)?, lying.clone().turned(turn), "{turn:?}");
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
        let chosen = SensorStage {
            demosaicing: Some(Demosaicing::Markesteijn1),
            ..SensorStage::default()
        };
        for (calibration, warnings) in [
            (calibration()?, vec![]),
            (other, vec![Warning::OtherLayout(Demosaicing::Markesteijn1)]),
        ] {
            let sensor = sensor(calibration, [5000, 1800, 1000])?;
            let developed = super::develop(&sensor, &chosen);
            assert_eq!(developed.warnings, warnings);
            let default = super::develop(&sensor, &SensorStage::default());
            assert_eq!(default.warnings, []);
            assert_eq!(developed.image, default.image);
            assert_all(&developed.image, [0.75, 0.1, 0.0]);
        }
        Ok(())
    }

    #[test]
    fn test_balance_uses_the_black_level_of_each_pixel() -> Result<(), Box<dyn Error>> {
        let mut calibration = calibration()?;
        calibration.black_levels[4][5] = 2600;
        let balanced = balance(&sensor(calibration, [2600; 3])?, &calibration.white_balance);
        assert_eq!(balanced[0], 0.0);
        assert!(balanced[1..6].iter().all(|value| *value > 0.1));
        Ok(())
    }
}
