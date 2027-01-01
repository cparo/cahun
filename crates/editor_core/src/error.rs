//! The errors of describing sensor values.

use thiserror::Error;

/// Why sensor values, or the description of them, cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SensorError {
    /// There are more or fewer values than the size says.
    #[error("the number of sensor values does not match the sensor's size")]
    WrongCount,
    /// The crop is tiny, or reaches outside the sensor.
    #[error("the crop is too small or does not fit the sensor")]
    BadCrop,
    /// Some 3x3 block of the color filter layout lacks a color.
    #[error("the color filter layout does not have every color in every 3x3 block")]
    BadLayout,
    /// The white level is not above every black level.
    #[error("a black level is not below the white level")]
    BadLevels,
    /// A white balance level is zero or not a number.
    #[error("a white balance level is not above zero")]
    BadWhiteBalance,
    /// The dynamic range push is not a plausible number of stops.
    #[error("the dynamic range push is out of range")]
    BadDynamicRangePush,
    /// The camera's colors cannot be converted to a standard color space.
    #[error("the camera's color matrix cannot be inverted")]
    BadColors,
}
