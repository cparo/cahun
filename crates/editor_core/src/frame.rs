//! The frame: the part of the upright photo that its picture shows.
//!
//! An image in the edit chain keeps all its pixels, and carries its frame with them. So an edit can read what lies
//! beyond the frame, and only [`Framed::cut`] leaves that out.

use crate::error::Abandoned;
use crate::image::{Image, Oklab};
use crate::part::Part;
use crate::sensor::{AspectRatio, SensorValues, Turn};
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
    fn largest_in(self, (width, height): (usize, usize)) -> Part {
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
        if self.as_shot.is_plausible() {
            self.as_shot.largest_in(self.size)
        } else {
            self.full()
        }
    }

    /// Whether the photo was cropped in the camera: whether its frame as shot leaves anything out.
    pub fn is_cropped(&self) -> bool {
        self.as_shot() != self.full()
    }
}

/// An image in the edit chain, with its frame. It has every pixel of the photo, also those outside the frame.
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
    /// Every pixel of the photo.
    pub(crate) image: Image<Oklab>,
    /// What the frame depends on.
    pub(crate) framing: Framing,
    /// The frame, in whole pixels of the photo.
    pub(crate) frame: Part,
}

impl Framed {
    /// An image that no edit has framed yet, of a photo with this ratio set in the camera.
    pub fn new(image: Image<Oklab>, as_shot: AspectRatio) -> Self {
        let framing = Framing::new((image.width(), image.height()), as_shot);
        Self {
            image,
            framing,
            frame: framing.full(),
        }
    }

    /// Every pixel of the photo, also those outside the frame.
    pub fn image(&self) -> &Image<Oklab> {
        &self.image
    }

    /// The frame, in pixels of the photo.
    pub fn frame(&self) -> Part {
        self.frame
    }

    /// The picture: the pixels inside the frame.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn cut(self, workers: &Workers) -> Result<Image<Oklab>, Abandoned> {
        if self.frame == self.framing.full() {
            return Ok(self.image);
        }
        self.image.part(&self.frame, workers)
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
        framed.frame = framed.framing.as_shot();
        let cut = framed.cut(&Workers::all())?;
        assert_eq!((cut.width(), cut.height()), (4, 4));
        let first: Vec<f32> = cut.pixels().iter().map(|pixel| pixel[0]).collect();
        assert_eq!(first[..5], [1.0, 2.0, 3.0, 4.0, 7.0]);
        Ok(())
    }
}
