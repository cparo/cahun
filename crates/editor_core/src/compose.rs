//! The compose edit, which sets a photo's frame, and the guide that is drawn over it meanwhile.

use std::fmt;

use crate::error::EditError;
use crate::frame::{Framing, MAX_STRETCH};
use crate::part::Part;
use crate::sensor::AspectRatio;

/// An edit that sets the bounds of the picture. It changes no pixel and discards none: what lies outside stays there for
/// later edits to read.
///
/// The user cannot place its frame yet. Until they do, it is the one that was set in the camera, whatever the ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compose {
    version: u32,
    ratio: Ratio,
    guide: Guide,
}

impl Compose {
    /// The versions of this edit, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// A compose edit of this version, with this ratio and guide.
    ///
    /// # Errors
    ///
    /// When there is no such version.
    pub fn new(version: u32, ratio: Ratio, guide: Guide) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        Ok(Self {
            version,
            ratio,
            guide,
        })
    }

    /// Which version of the edit this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// The ratio that the frame is to have.
    pub fn ratio(&self) -> Ratio {
        self.ratio
    }

    /// The guide. It never changes the image.
    pub fn guide(&self) -> Guide {
        self.guide
    }

    /// The same edit for a photo with this framing: a ratio of two numbers gets the photo's orientation, so that 3:2
    /// becomes 2:3 if the photo is higher than wide.
    pub(crate) fn suited_to(self, framing: &Framing) -> Self {
        let (width, height) = framing.size();
        let ratio = match self.ratio {
            Ratio::Of(ratio) => Ratio::Of(ratio.turned_like((width, height))),
            other => other,
        };
        Self { ratio, ..self }
    }

    /// The frame after the edit, in a photo with this framing that has the frame `before`.
    pub(crate) fn frame(&self, framing: &Framing, before: Part) -> Part {
        // Nothing but a compose edit sets a frame, and each gives the one as shot. So that already lies in `before`.
        before.overlap(&framing.as_shot()).unwrap_or(before)
    }
}

impl Default for Compose {
    /// Version 1, as shot and with the default guide.
    fn default() -> Self {
        Self {
            version: 1,
            ratio: Ratio::default(),
            guide: Guide::default(),
        }
    }
}

/// The shape of a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ratio {
    /// The ratio set in the camera.
    #[default]
    AsShot,
    /// Any, as the user drags it.
    Free,
    /// That of the whole image.
    FullImage,
    /// That of two numbers, such as 16:9.
    Of(ChosenRatio),
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AsShot => f.write_str("as shot"),
            Self::Free => f.write_str("free"),
            Self::FullImage => f.write_str("full image"),
            Self::Of(ratio) => ratio.fmt(f),
        }
    }
}

/// A ratio of two whole numbers that a frame can have: each from 1 to [`MAX`](Self::MAX), and neither more than 100
/// times the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChosenRatio(AspectRatio);

impl ChosenRatio {
    /// The largest number in one.
    pub const MAX: u32 = 10_000;

    /// The most that one number can be larger than the other, as many times.
    pub const MAX_STRETCH: u32 = MAX_STRETCH;

    /// The ratio of these numbers, or `None` if they are not allowed.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let ratio = AspectRatio { width, height };
        let is_allowed = width.max(height) <= Self::MAX && ratio.is_plausible();
        is_allowed.then_some(Self(ratio))
    }

    /// The ratio written as `text`: two numbers in digits with a colon between, such as `7:5`. `None` if it is
    /// anything else, or they are not allowed.
    pub fn parse(text: &str) -> Option<Self> {
        let (width, height) = text.split_once(':')?;
        // `u32` would also read a plus sign.
        let number = |digits: &str| {
            let is_plain = digits.bytes().all(|byte| byte.is_ascii_digit());
            digits.parse().ok().filter(|_| is_plain)
        };
        Self::new(number(width)?, number(height)?)
    }

    /// The ratio, lying if the image of this width and height does, and standing if that does.
    fn turned_like(self, (width, height): (usize, usize)) -> Self {
        let (one, other) = (self.0.width, self.0.height);
        let is_across = (width > height && one < other) || (width < height && one > other);
        if is_across {
            Self(self.0.swapped())
        } else {
            self
        }
    }
}

impl fmt::Display for ChosenRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.0.width, self.0.height)
    }
}

/// The lines drawn over the picture while it is composed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guide {
    /// None.
    None,
    /// Through the middle, across and down.
    CenterLines,
    /// At one and two thirds.
    Thirds,
    /// At 38.2% and 61.8%, with or without a spiral.
    GoldenRatio(Option<Spiral>),
    /// From corner to corner.
    Diagonals,
}

impl Default for Guide {
    fn default() -> Self {
        Self::GoldenRatio(None)
    }
}

/// How a golden spiral lies in the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spiral {
    /// The quadrant that its center lies in.
    pub quadrant: Quadrant,
    /// Which way it winds inward.
    pub direction: Direction,
    /// Whether it is stretched to fill the frame. Otherwise it keeps its true proportions.
    pub stretched: bool,
}

impl Default for Spiral {
    fn default() -> Self {
        Self {
            quadrant: Quadrant::LowerRight,
            direction: Direction::Clockwise,
            stretched: true,
        }
    }
}

/// A quarter of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quadrant {
    /// At the top left.
    UpperLeft,
    /// At the top right.
    UpperRight,
    /// At the bottom left.
    LowerLeft,
    /// At the bottom right.
    LowerRight,
}

/// A way to turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// As the hands of a clock do.
    Clockwise,
    /// The other way.
    Counterclockwise,
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_parse_reads_only_two_plausible_whole_numbers() {
        for good in ["7:5", "1:1", "16:9", "10000:9999", "100:1", "1:100"] {
            let found = ChosenRatio::parse(good).map(|ratio| ratio.to_string());
            assert_eq!(found.as_deref(), Some(good));
        }
        for bad in [
            "",
            ":",
            "7",
            "7:",
            ":5",
            "7:5:3",
            "0:5",
            "5:0",
            "0:0",
            "-7:5",
            "7:-5",
            "+7:5",
            "7 : 5",
            " 7:5",
            "7.5:5",
            "7/5",
            "nan:1",
            "inf:1",
            "1e3:1",
            "101:1",
            "1:101",
            "10001:10000",
            "4294967297:1",
            "99999999999999999999:99999999999999999999",
            "七:五",
        ] {
            assert_eq!(ChosenRatio::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn test_suited_to_follows_the_photo_s_orientation() -> Result<(), Box<dyn Error>> {
        let three_two = AspectRatio {
            width: 3,
            height: 2,
        };
        for (size, ratio, expected) in [
            ((60, 40), "3:2", "3:2"),
            ((40, 60), "3:2", "2:3"),
            ((60, 40), "2:3", "3:2"),
            ((40, 60), "2:3", "2:3"),
            ((40, 60), "1:1", "1:1"),
            ((50, 50), "3:2", "3:2"),
        ] {
            let ratio = Ratio::Of(ChosenRatio::parse(ratio).ok_or("no ratio")?);
            let compose = Compose::new(1, ratio, Guide::Thirds)?;
            let found = compose.suited_to(&Framing::new(size, three_two));
            assert_eq!(found.ratio().to_string(), expected, "{size:?}");
            assert_eq!(found.guide(), Guide::Thirds);
        }
        Ok(())
    }

    #[test]
    fn test_new_rejects_an_unknown_version() {
        for version in [0, 2] {
            let found = Compose::new(version, Ratio::AsShot, Guide::None);
            assert_eq!(found, Err(EditError::UnknownVersion(version)));
        }
    }
}
