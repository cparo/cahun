//! The errors of describing sensor values and edits.

use thiserror::Error;

use crate::setting::NumberSetting;
use crate::tone_curve::ToneCurve;

/// The work was abandoned through its switch before it was done, so there is no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the work was abandoned")]
pub struct Abandoned;

/// Why an edit cannot be made with this version or these settings.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum EditError {
    /// This Cahun has no such version of the edit.
    #[error("this edit has no version {0}")]
    UnknownVersion(u32),
    /// A setting is outside its range.
    #[error("{value} is not {allowed}")]
    OutOfRange {
        /// The value it was given.
        value: f32,
        /// What the setting may be.
        allowed: NumberSetting,
    },
    /// The center or the size of a frame has a number that is not finite, or the size one that is not above 0.
    #[error("a frame needs a finite center and a finite size above 0")]
    BadFrame,
    /// The points of a tone curve do not make a curve.
    #[error(transparent)]
    BadCurve(#[from] CurveError),
}

/// Why points do not make a tone curve. Points are numbered from 1. What concerns two neighbors has the
/// number of the first.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum CurveError {
    /// There are this many points.
    #[error(
        "the number of points is {0}, but must be from {min} to {max}",
        min = ToneCurve::MIN_POINTS,
        max = ToneCurve::MAX_POINTS
    )]
    PointCount(usize),
    /// A point or a handle has this value.
    #[error("point {0}: {1} is not {allowed}", allowed = ToneCurve::GRID)]
    OffGrid(usize, f32),
    /// The first point is not at the dark end.
    #[error("point 1: the input of the first point must be {}", ToneCurve::GRID.min)]
    FirstInput,
    /// The last point is not at the bright end.
    #[error("point {0}: the input of the last point must be {max}", max = ToneCurve::GRID.max)]
    LastInput(usize),
    /// The first point has a left handle.
    #[error("point 1: the first point cannot have a left handle")]
    HandleBeforeFirst,
    /// The last point has a right handle.
    #[error("point {0}: the last point cannot have a right handle")]
    HandleAfterLast(usize),
    /// A point other than the first has no left handle.
    #[error("point {0}: the left handle is missing")]
    NoLeftHandle(usize),
    /// A point other than the last has no right handle.
    #[error("point {0}: the right handle is missing")]
    NoRightHandle(usize),
    /// The handles of a point that is not split form a corner.
    #[error(
        "point {0}: the handles are more than 1 degree out of line, which only a point with split \
         handles may have"
    )]
    OutOfLine(usize),
    /// A point's input is not above that of the one before.
    #[error("points {0} and {next}: the inputs must be in rising order", next = .0 + 1)]
    OutOfOrder(usize),
    /// An input has more than one output.
    #[error("points {0} and {next}: the curve between them turns back on itself", next = .0 + 1)]
    TurnsBack(usize),
    /// The curve falls without permission.
    #[error(
        "points {0} and {next}: the curve between them falls, but falling curves are not allowed",
        next = .0 + 1
    )]
    Falls(usize),
}

impl CurveError {
    /// The number of the point it concerns, or of the first of two. `None` if it concerns them all.
    pub fn point(&self) -> Option<usize> {
        match self {
            Self::PointCount(_) => None,
            Self::FirstInput | Self::HandleBeforeFirst => Some(1),
            Self::OffGrid(number, _)
            | Self::LastInput(number)
            | Self::HandleAfterLast(number)
            | Self::NoLeftHandle(number)
            | Self::NoRightHandle(number)
            | Self::OutOfLine(number)
            | Self::OutOfOrder(number)
            | Self::TurnsBack(number)
            | Self::Falls(number) => Some(*number),
        }
    }
}

/// Why a place that the user picked gives no white balance. Its text is for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PickError {
    /// Most of it is blown out.
    #[error("that place is blown out, so its color is not known")]
    BlownOut,
    /// It is nearly black.
    #[error("that place is too dark to tell its color")]
    Dark,
    /// No temperature and tint that can be set make it neutral.
    #[error("no temperature and tint make that place neutral")]
    NoLight,
}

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
    /// A white balance level is zero or not a number, or far above another.
    #[error("the white balance levels are not plausible")]
    BadWhiteBalance,
    /// The dynamic range push is not a plausible number of stops.
    #[error("the dynamic range push is out of range")]
    BadDynamicRangePush,
    /// The highlight room is not a plausible number of stops.
    #[error("the highlight room is out of range")]
    BadHighlightRoom,
    /// The aspect ratio has no width or no height.
    #[error("the aspect ratio has a zero in it")]
    BadAspectRatio,
    /// The camera's colors cannot be converted to a standard color space.
    #[error("the camera's color matrix is not plausible")]
    BadColors,
}
