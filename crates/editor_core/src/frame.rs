//! The frame: the part of the photo that its picture shows.
//!
//! An image in the edit chain carries its frame with its pixels. It has more of them than lie inside, so that an edit can read
//! what lies beyond the frame, and only [`Framed::cut`] leaves that out.

use crate::error::Abandoned;
use crate::image::{Image, Oklab};
use crate::part::Part;
use crate::sensor::{AspectRatio, SensorValues, Turn};
use crate::turning::Pose;
use crate::workers::Workers;

/// The most that one side of a picture can be longer than the other, as many times. A camera's ratio beyond it is taken for a mistake.
pub(crate) const MAX_STRETCH: u32 = 100;

impl AspectRatio {
    /// The ratio once the image is turned by this much.
    pub(crate) fn after(self, turn: Turn) -> Self {
        match turn {
            Turn::None | Turn::Half => self,
            Turn::Clockwise | Turn::Counterclockwise => self.swapped(),
        }
    }

    /// The ratio with its two sides swapped.
    pub(crate) fn swapped(self) -> Self {
        Self {
            width: self.height,
            height: self.width,
        }
    }

    /// Whether neither side is zero or more than [`MAX_STRETCH`] times as long as the other.
    pub(crate) fn is_plausible(self) -> bool {
        let (short, long) = (self.width.min(self.height), self.width.max(self.height));
        short > 0 && long <= short.saturating_mul(MAX_STRETCH)
    }

    /// The largest centered part with this ratio of an area with this width and height.
    ///
    /// The side that fits is kept, and the other is rounded to the nearest whole pixel. An area that is one of the sizes
    /// that this can give is kept whole, so doing it again changes nothing. If the pixels left over at both ends are
    /// odd, there is one fewer at the left or top.
    pub(crate) fn largest_in(self, (width, height): (usize, usize)) -> Part {
        let whole = Part::whole((width, height));
        // Wide enough that no side and ratio can overflow.
        let scaled = |side: usize, by: u32, over: u32| {
            let (by, over) = (u128::from(by), u128::from(over));
            (2 * side as u128 * by + over) / (2 * over)
        };
        let fitted_width = scaled(height, self.width, self.height);
        let fitted_height = scaled(width, self.height, self.width);
        // At most the side itself, so it is no longer than a `usize` can say.
        let shorter = |fitted: u128, side: usize| usize::try_from(fitted).unwrap_or(side).max(1);
        if fitted_width == width as u128 || fitted_height == height as u128 {
            whole
        } else if fitted_width < width as u128 {
            let fitted = shorter(fitted_width, width);
            Part {
                left: (width - fitted) / 2,
                width: fitted,
                ..whole
            }
        } else {
            let fitted = shorter(fitted_height, height).min(height);
            Part {
                top: (height - fitted) / 2,
                height: fitted,
                ..whole
            }
        }
    }
}

/// What a photo's frames depend on: its size and the ratio that was set in the camera, both once it is upright.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Framing {
    size: (usize, usize),
    as_shot: AspectRatio,
}

impl Framing {
    /// That of the photo with these sensor values.
    pub fn of(sensor: &SensorValues) -> Self {
        let (crop, calibration) = (sensor.crop(), sensor.calibration());
        let size = match calibration.turn {
            Turn::None | Turn::Half => (crop.width, crop.height),
            Turn::Clockwise | Turn::Counterclockwise => (crop.height, crop.width),
        };
        Self::new(size, calibration.aspect_ratio.after(calibration.turn))
    }

    /// That of an upright photo with this width and height, and this ratio set in the camera.
    pub fn new(size: (usize, usize), as_shot: AspectRatio) -> Self {
        Self { size, as_shot }
    }

    /// The width and height of the whole photo.
    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// The frame of the whole photo.
    pub fn full(&self) -> Part {
        Part::whole(self.size)
    }

    /// The frame that was set in the camera: the largest centered one with its ratio. It is the whole photo if that
    /// has the ratio already, and if the ratio is so stretched that it can only be a mistake.
    pub fn as_shot(&self) -> Part {
        self.ratio_as_shot().largest_in(self.size)
    }

    /// The ratio that was set in the camera. One that can only be a mistake counts as that of the whole photo.
    pub(crate) fn ratio_as_shot(&self) -> AspectRatio {
        if self.as_shot.is_plausible() {
            return self.as_shot;
        }
        // No photo has sides that are too long for it.
        let side = |side: usize| u32::try_from(side).unwrap_or(u32::MAX);
        AspectRatio {
            width: side(self.size.0),
            height: side(self.size.1),
        }
    }

    /// Whether the photo was cropped in the camera: whether its frame as shot leaves anything out.
    pub fn is_cropped(&self) -> bool {
        self.as_shot() != self.full()
    }
}

/// The frame of an image in the edit chain, and how the photo lies in that image.
///
/// Two are equal only if they show the same part of the photo at the same angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pose: Pose,
    part: Part,
    /// The angle of the compose edit that is in use, if it is all that this receives.
    opened: Option<f32>,
}

impl Frame {
    /// The frame that is this part of an image with this pose.
    pub(crate) fn new(pose: Pose, part: Part) -> Self {
        Self {
            pose,
            part,
            opened: None,
        }
    }

    /// The frame that holds all that a compose edit receives, which is this part of an image with this pose. That edit turned it
    /// by this many degrees, so the corners can lie outside the photo.
    pub(crate) fn open(pose: Pose, part: Part, degrees: f32) -> Self {
        Self {
            opened: Some(degrees),
            ..Self::new(pose, part)
        }
    }

    /// The frame that is all of an upright photo with this width and height.
    pub fn whole(size: (usize, usize)) -> Self {
        Self::new(Pose::upright(size), Part::whole(size))
    }

    /// How the photo lies in the image.
    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    /// Which part of the image it is. That is also the part of the upright photo, unless a compose edit turned it.
    pub fn part(&self) -> Part {
        self.part
    }

    /// Whether it is not one that the photo is ever cut to, but all that there is to place one in
    /// ([`EditChain::opened`](crate::edit::EditChain::opened)).
    pub fn is_open(&self) -> bool {
        self.opened.is_some()
    }

    /// By how many degrees the compose edit in use turned an open one.
    pub(crate) fn opened_angle(&self) -> Option<f32> {
        self.opened
    }

    /// Where the picture inside `other` is in the picture inside this one, in pixels from its top left corner. `None` if the photo
    /// lies otherwise there, or some of it is outside.
    pub fn part_of(&self, other: &Self) -> Option<Part> {
        let is_inside = self.pose == other.pose && self.part.holds(&other.part);
        is_inside.then(|| other.part.within(&self.part))
    }

    /// The width and height of the picture inside it.
    pub fn size(&self) -> (usize, usize) {
        self.part.size()
    }

    /// The column and row of the whole upright photo that this pixel of the picture shows.
    pub fn photo_pixel(&self, (column, row): (usize, usize)) -> (usize, usize) {
        let column = (self.part.left + column) as f64 + 0.5;
        let row = (self.part.top + row) as f64 + 0.5;
        // What is left of a negative number is 0.
        let [column, row] = (self.pose.to_photo([column, row])).map(|place| place as usize);
        let (width, height) = self.pose.photo();
        (column.min(width - 1), row.min(height - 1))
    }
}

/// An image in the edit chain, with its frame. Until a compose edit turns it, it has every pixel of the photo, also those outside
/// the frame. From then on, it has those that the rest of the chain needs.
///
/// What is exported is the picture that [`cut`](Self::cut) gives, and it cannot be forgotten:
///
/// ```compile_fail,E0308
/// use editor_core::color::fit_to_srgb;
/// use editor_core::frame::Framed;
/// use editor_core::workers::Workers;
///
/// fn export(edited: Framed) {
///     let _ = fit_to_srgb(edited, &Workers::all());
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Framed {
    /// The pixels that it has.
    pub(crate) image: Image<Oklab>,
    /// Which ones of the whole image those are.
    pub(crate) has: Part,
    /// What the frame depends on.
    pub(crate) framing: Framing,
    /// The frame, which lies in that part.
    pub(crate) frame: Frame,
}

impl Framed {
    /// An image that no edit has framed yet, of a photo with this ratio set in the camera.
    pub fn new(image: Image<Oklab>, as_shot: AspectRatio) -> Self {
        let framing = Framing::new((image.width(), image.height()), as_shot);
        Self {
            image,
            has: framing.full(),
            framing,
            frame: Frame::whole(framing.size()),
        }
    }

    /// Every pixel that it has, also those outside the frame.
    pub fn image(&self) -> &Image<Oklab> {
        &self.image
    }

    /// The frame.
    pub fn frame(&self) -> Frame {
        self.frame
    }

    /// The pixels in this part of the whole image, all of which it must have.
    pub(crate) fn pixels_in(
        &self,
        part: &Part,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        self.image.part(&part.within(&self.has), workers)
    }

    /// The picture: the pixels inside the frame.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn cut(self, workers: &Workers) -> Result<Image<Oklab>, Abandoned> {
        if self.frame.part == self.has {
            return Ok(self.image);
        }
        self.pixels_in(&self.frame.part, workers)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::sensor::Crop;
    use crate::sensor::tests::calibration;

    fn ratio(width: u32, height: u32) -> AspectRatio {
        AspectRatio { width, height }
    }

    fn part(left: usize, top: usize, width: usize, height: usize) -> Part {
        Part {
            left,
            top,
            width,
            height,
        }
    }

    #[test]
    fn test_as_shot_is_the_largest_centered_frame_on_whole_pixels() {
        for (size, as_shot, expected) in [
            ((6000, 4000), ratio(16, 9), part(0, 312, 6000, 3375)),
            ((6000, 4000), ratio(1, 1), part(1000, 0, 4000, 4000)),
            ((6000, 4000), ratio(3, 2), part(0, 0, 6000, 4000)),
            ((4000, 6000), ratio(9, 16), part(312, 0, 3375, 6000)),
            ((4000, 6000), ratio(1, 1), part(0, 1000, 4000, 4000)),
            ((4000, 6000), ratio(2, 3), part(0, 0, 4000, 6000)),
            // Rounded to the nearest pixel: 2857.14 and 4285.71.
            ((4000, 3000), ratio(7, 5), part(0, 71, 4000, 2857)),
            ((6000, 4400), ratio(7, 5), part(0, 57, 6000, 4286)),
            // As close to the ratio as whole pixels can be.
            ((6001, 4001), ratio(3, 2), part(0, 0, 6001, 4001)),
            ((6001, 4000), ratio(3, 2), part(0, 0, 6000, 4000)),
            ((3, 3), ratio(100, 1), part(0, 1, 3, 1)),
        ] {
            let framing = Framing::new(size, as_shot);
            assert_eq!(framing.as_shot(), expected, "{size:?} at {as_shot:?}");
            assert_eq!(framing.is_cropped(), expected != Part::whole(size));
        }
    }

    #[test]
    fn test_a_frame_of_a_frame_with_the_same_ratio_is_all_of_it() {
        for (width, height) in [(6000, 4000), (4000, 6000), (401, 299), (17, 90)] {
            for (one, other) in [(16, 9), (7, 5), (100, 99), (3, 7), (1, 1), (9973, 100)] {
                let as_shot = ratio(one, other);
                let frame = as_shot.largest_in((width, height));
                let size = frame.size();
                assert!(Part::whole((width, height)).holds(&frame));
                assert_eq!(as_shot.largest_in(size), Part::whole(size), "{as_shot:?}");
            }
        }
    }

    #[test]
    fn test_an_absurd_ratio_gives_the_whole_photo() {
        for as_shot in [
            ratio(0, 0),
            ratio(0, 9),
            ratio(16, 0),
            ratio(101, 1),
            ratio(199, 1),
            ratio(1, u32::MAX),
            ratio(u32::MAX, 1),
        ] {
            let framing = Framing::new((6000, 4000), as_shot);
            assert_eq!(framing.as_shot(), framing.full(), "{as_shot:?}");
        }
        // Large numbers alone are no mistake.
        let framing = Framing::new((6000, 4000), ratio(u32::MAX, u32::MAX));
        assert_eq!(framing.as_shot(), part(1000, 0, 4000, 4000));
    }

    #[test]
    fn test_of_follows_every_orientation() -> Result<(), Box<dyn Error>> {
        let crop = Crop {
            top: 1,
            left: 2,
            width: 60,
            height: 40,
        };
        for (turn, size, expected) in [
            (Turn::None, (60, 40), part(0, 3, 60, 34)),
            (Turn::Half, (60, 40), part(0, 3, 60, 34)),
            (Turn::Clockwise, (40, 60), part(3, 0, 34, 60)),
            (Turn::Counterclockwise, (40, 60), part(3, 0, 34, 60)),
        ] {
            let calibration = crate::sensor::Calibration {
                turn,
                aspect_ratio: ratio(16, 9),
                ..calibration()?
            };
            let sensor = SensorValues::new(vec![2000; 64 * 42], 64, crop, calibration)?;
            let framing = Framing::of(&sensor);
            assert_eq!(framing.size(), size, "{turn:?}");
            assert_eq!(framing.as_shot(), expected, "{turn:?}");
        }
        Ok(())
    }

    #[test]
    fn test_cut_gives_the_pixels_inside_the_frame() -> Result<(), Box<dyn Error>> {
        let pixels = (0..6 * 4).map(|at| [at as f32; 3]).collect();
        let image = Image::<Oklab>::new(6, pixels).ok_or("no image")?;
        let mut framed = Framed::new(image.clone(), ratio(1, 1));
        assert_eq!(framed.clone().cut(&Workers::all())?, image);
        framed.frame = Frame::new(*framed.frame.pose(), framed.framing.as_shot());
        let cut = framed.cut(&Workers::all())?;
        assert_eq!((cut.width(), cut.height()), (4, 4));
        let first: Vec<f32> = cut.pixels().iter().map(|pixel| pixel[0]).collect();
        assert_eq!(first[..5], [1.0, 2.0, 3.0, 4.0, 7.0]);
        Ok(())
    }
}
