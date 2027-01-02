//! Sensor values, and what is needed to use them, in types that do not depend on the camera's file
//! format.

use crate::color::CameraColors;
use crate::error::SensorError;

/// The rows and columns after which a color filter layout repeats.
pub const TILE: usize = 6;

/// The most that one white balance level can be above another. Raw files hold levels of 16 bits.
const MAX_LEVEL_RATIO: f32 = 65_536.0;

/// The largest plausible dynamic range push or highlight room, in stops either way.
const MAX_STOPS: f32 = 10.0;

/// The color of the filter over one pixel of the sensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterColor {
    /// Red.
    Red,
    /// Green.
    Green,
    /// Blue.
    Blue,
}

/// Which color each pixel of the sensor records: rows of a tile that repeats from the sensor's top
/// left corner. Every 3x3 block has every color, as in Fujifilm's X-Trans layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilterLayout([[FilterColor; TILE]; TILE]);

impl FilterLayout {
    /// A layout with this tile.
    ///
    /// # Errors
    ///
    /// When a 3x3 block anywhere in the layout lacks a color.
    pub fn new(tile: [[FilterColor; TILE]; TILE]) -> Result<Self, SensorError> {
        let layout = Self(tile);
        let block_has = |row: usize, column: usize, color| {
            (0..9).any(|i| layout.color(row + i / 3, column + i % 3) == color)
        };
        for start in 0..TILE * TILE {
            for color in [FilterColor::Red, FilterColor::Green, FilterColor::Blue] {
                if !block_has(start / TILE, start % TILE, color) {
                    return Err(SensorError::BadLayout);
                }
            }
        }
        Ok(layout)
    }

    /// The color that the pixel in this row and column of the sensor records.
    pub fn color(&self, row: usize, column: usize) -> FilterColor {
        self.0[row % TILE][column % TILE]
    }
}

/// The part of the sensor that makes the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    /// The first row used.
    pub top: usize,
    /// The first column used.
    pub left: usize,
    /// The number of columns used. At least 3.
    pub width: usize,
    /// The number of rows used. At least 3.
    pub height: usize,
}

/// How strongly to amplify each color so that what the camera took for white becomes neutral. Only
/// their ratios matter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhiteBalance {
    /// The level of red.
    pub red: f32,
    /// The level of green.
    pub green: f32,
    /// The level of blue.
    pub blue: f32,
}

/// The shape a photo was framed for: its width compared with its height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AspectRatio {
    /// The share of the width. Not zero.
    pub width: u32,
    /// The share of the height. Not zero.
    pub height: u32,
}

/// How far to turn an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// Not at all.
    None,
    /// A quarter turn clockwise.
    Clockwise,
    /// Half a turn.
    Half,
    /// A quarter turn counterclockwise.
    Counterclockwise,
}

impl Turn {
    /// The turn that undoes this one.
    pub(crate) fn reversed(self) -> Self {
        match self {
            Self::Clockwise => Self::Counterclockwise,
            Self::Counterclockwise => Self::Clockwise,
            other => other,
        }
    }
}

/// What the numbers from the sensor mean, and how the camera was held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calibration {
    /// Which color each pixel records.
    pub layout: FilterLayout,
    /// The value of a pixel that got no light, for each pixel of a tile that repeats from the
    /// sensor's top left corner.
    pub black_levels: [[u16; TILE]; TILE],
    /// The highest value a pixel can record.
    pub white_level: u16,
    /// The white balance the camera chose.
    pub white_balance: WhiteBalance,
    /// The camera's colors.
    pub colors: CameraColors,
    /// How much to brighten the image, in stops, to make up for a sensor exposed darker to protect
    /// highlights. It is not exposure compensation, the photographer's own choice, which changes
    /// nothing here.
    pub dynamic_range_push: f32,
    /// How many stops above white the file can record. It chooses the starting tone curve.
    pub highlight_room: f32,
    /// How to turn the image upright.
    pub turn: Turn,
    /// The aspect ratio that was set in the camera, for the image before it is turned. The sensor values cover
    /// the whole image, whatever it is.
    pub aspect_ratio: AspectRatio,
}

/// The numbers the camera's sensor recorded, one color for each pixel, exactly as recorded.
#[derive(Debug, Clone, PartialEq)]
pub struct SensorValues {
    values: Vec<u16>,
    width: usize,
    crop: Crop,
    calibration: Calibration,
}

impl SensorValues {
    /// The `values` of a sensor with rows of `width` pixels, row by row from the top left.
    ///
    /// # Errors
    ///
    /// When the parts contradict each other or could not be developed.
    pub fn new(
        values: Vec<u16>,
        width: usize,
        crop: Crop,
        calibration: Calibration,
    ) -> Result<Self, SensorError> {
        if width == 0 || values.is_empty() || !values.len().is_multiple_of(width) {
            return Err(SensorError::WrongCount);
        }
        let height = values.len() / width;
        let fits = |start: usize, length: usize, limit: usize| {
            length >= 3 && start.checked_add(length).is_some_and(|end| end <= limit)
        };
        if !fits(crop.left, crop.width, width) || !fits(crop.top, crop.height, height) {
            return Err(SensorError::BadCrop);
        }
        let mut black_levels = calibration.black_levels.iter().flatten();
        if black_levels.any(|black| *black >= calibration.white_level) {
            return Err(SensorError::BadLevels);
        }
        let WhiteBalance { red, green, blue } = calibration.white_balance;
        if ![red, green, blue]
            .iter()
            .all(|level| level.is_finite() && *level > 0.0)
            || red.max(green).max(blue) / MAX_LEVEL_RATIO > red.min(green).min(blue)
        {
            return Err(SensorError::BadWhiteBalance);
        }
        // Written so that it also rejects NaN.
        let plausible = -MAX_STOPS..=MAX_STOPS;
        if !plausible.contains(&calibration.dynamic_range_push) {
            return Err(SensorError::BadDynamicRangePush);
        }
        if !plausible.contains(&calibration.highlight_room) {
            return Err(SensorError::BadHighlightRoom);
        }
        if calibration.aspect_ratio.width == 0 || calibration.aspect_ratio.height == 0 {
            return Err(SensorError::BadAspectRatio);
        }
        Ok(Self {
            values,
            width,
            crop,
            calibration,
        })
    }

    /// The values of the whole sensor, row by row from the top left.
    pub fn values(&self) -> &[u16] {
        &self.values
    }

    /// How much memory the values take, in bytes.
    pub fn bytes(&self) -> usize {
        size_of_val(self.values.as_slice())
    }

    /// The number of pixels in a row of the whole sensor.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The part that makes the picture.
    pub fn crop(&self) -> Crop {
        self.crop
    }

    /// What the values mean.
    pub fn calibration(&self) -> &Calibration {
        &self.calibration
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;

    use super::*;

    /// The layout of the X-E3's sensor.
    pub(crate) fn x_trans() -> Result<FilterLayout, SensorError> {
        let tile = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"];
        let mut colors = [[FilterColor::Green; TILE]; TILE];
        for (row, letters) in tile.iter().enumerate() {
            for (column, letter) in letters.chars().enumerate() {
                match letter {
                    'R' => colors[row][column] = FilterColor::Red,
                    'B' => colors[row][column] = FilterColor::Blue,
                    _ => {}
                }
            }
        }
        FilterLayout::new(colors)
    }

    /// Plain numbers, with colors that are already sRGB's.
    pub(crate) fn calibration() -> Result<Calibration, SensorError> {
        Ok(Calibration {
            layout: x_trans()?,
            black_levels: [[1000; TILE]; TILE],
            white_level: 9000,
            white_balance: WhiteBalance {
                red: 300.0,
                green: 200.0,
                blue: 600.0,
            },
            colors: CameraColors::from_xyz_to_camera([
                [3.2406, -1.5372, -0.4986],
                [-0.9689, 1.8758, 0.0415],
                [0.0557, -0.2040, 1.0570],
            ])?,
            dynamic_range_push: 0.0,
            highlight_room: 0.0,
            turn: Turn::None,
            aspect_ratio: AspectRatio {
                width: 3,
                height: 2,
            },
        })
    }

    const CROP: Crop = Crop {
        top: 1,
        left: 2,
        width: 3,
        height: 4,
    };

    #[test]
    fn test_layout_new_accepts_x_trans_and_rejects_a_missing_color() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        assert_eq!(layout.color(6, 7), FilterColor::Blue);
        let green = [[FilterColor::Green; TILE]; TILE];
        assert_eq!(FilterLayout::new(green), Err(SensorError::BadLayout));
        Ok(())
    }

    #[test]
    fn test_new_rejects_wrong_sizes() -> Result<(), Box<dyn Error>> {
        let make =
            |count, width, crop| SensorValues::new(vec![0; count], width, crop, calibration()?);
        assert!(make(30, 6, CROP).is_ok());
        assert_eq!(make(31, 6, CROP), Err(SensorError::WrongCount));
        assert_eq!(make(0, 6, CROP), Err(SensorError::WrongCount));
        assert_eq!(make(30, 0, CROP), Err(SensorError::WrongCount));
        for crop in [
            Crop { left: 4, ..CROP },
            Crop { top: 2, ..CROP },
            Crop { width: 2, ..CROP },
            Crop {
                top: usize::MAX,
                ..CROP
            },
        ] {
            assert_eq!(make(30, 6, crop), Err(SensorError::BadCrop), "{crop:?}");
        }
        Ok(())
    }

    #[test]
    fn test_new_rejects_unusable_calibration() -> Result<(), Box<dyn Error>> {
        let make = |calibration| SensorValues::new(vec![0; 30], 6, CROP, calibration);
        let good = calibration()?;
        let mut black = good;
        black.black_levels[5][5] = 9000;
        assert_eq!(make(black), Err(SensorError::BadLevels));
        for level in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let mut balance = good;
            balance.white_balance.blue = level;
            assert_eq!(make(balance), Err(SensorError::BadWhiteBalance), "{level}");
        }
        let mut balance = good;
        balance.white_balance = WhiteBalance {
            red: 1.0,
            green: 65_535.0,
            blue: 1.0,
        };
        assert!(make(balance).is_ok());
        balance.white_balance.red = 0.9;
        assert_eq!(make(balance), Err(SensorError::BadWhiteBalance));
        for dynamic_range_push in [-11.0, f32::NAN] {
            let push = Calibration {
                dynamic_range_push,
                ..good
            };
            assert_eq!(make(push), Err(SensorError::BadDynamicRangePush));
        }
        for highlight_room in [11.0, f32::NAN] {
            let room = Calibration {
                highlight_room,
                ..good
            };
            assert_eq!(make(room), Err(SensorError::BadHighlightRoom));
        }
        for (width, height) in [(0, 2), (3, 0)] {
            let ratio = Calibration {
                aspect_ratio: AspectRatio { width, height },
                ..good
            };
            assert_eq!(make(ratio), Err(SensorError::BadAspectRatio));
        }
        Ok(())
    }
}
