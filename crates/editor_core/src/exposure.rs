//! The exposure edit.

use crate::error::{Abandoned, EditError};
use crate::image::{Image, Oklab};
use crate::setting::NumberSetting;
use crate::workers::Workers;

/// An edit that multiplies light by a number of stops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exposure {
    version: u32,
    stops: f32,
}

impl Exposure {
    /// The versions of this edit, oldest first.
    pub const VERSIONS: &[u32] = &[1];

    /// How many stops brighter the image becomes.
    pub const STOPS: NumberSetting = NumberSetting {
        min: -5.0,
        max: 5.0,
        default: 0.0,
    };

    /// An exposure edit of this version, with these settings.
    ///
    /// # Errors
    ///
    /// When there is no such version, or a setting is out of range.
    pub fn new(version: u32, stops: f32) -> Result<Self, EditError> {
        if !Self::VERSIONS.contains(&version) {
            return Err(EditError::UnknownVersion(version));
        }
        Ok(Self {
            version,
            stops: Self::STOPS.check(stops)?,
        })
    }

    /// Which version of the edit this is.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// How many stops brighter the image becomes.
    pub fn stops(&self) -> f32 {
        self.stops
    }

    /// The image with this edit applied. No value is limited.
    pub(crate) fn apply(
        &self,
        image: Image<Oklab>,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        // Oklab's numbers all grow with the cube root of light.
        let factor = (self.stops / 3.0).exp2();
        image.map(workers, |pixel| pixel.map(|value| value * factor))
    }
}

/// The newest version, with every setting at its default.
impl Default for Exposure {
    fn default() -> Self {
        Self {
            version: 1,
            stops: Self::STOPS.default,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::color::{srgb_from_oklab, to_oklab};
    use crate::image::LinearSrgb;

    /// Dark, ordinary, outside sRGB, and brighter than white.
    const LINEAR: [[f32; 3]; 5] = [
        [0.0; 3],
        [0.001, 0.002, 0.0005],
        [0.2, 0.5, 0.1],
        [-0.1, 0.6, 1.2],
        [3.3, 8.0, 5.0],
    ];

    fn image() -> Result<Image<Oklab>, Box<dyn Error>> {
        let linear: Image<LinearSrgb> = Image::new(5, LINEAR.to_vec()).ok_or("no image")?;
        Ok(to_oklab(linear, &Workers::all())?)
    }

    #[test]
    fn test_new_checks_the_version_and_the_range() -> Result<(), Box<dyn Error>> {
        let exposure = Exposure::new(1, -5.0)?;
        assert_eq!((exposure.version(), exposure.stops()), (1, -5.0));
        assert!(Exposure::new(1, 5.0).is_ok());
        assert_eq!(Exposure::new(2, 0.0), Err(EditError::UnknownVersion(2)));
        for stops in [-5.01, 5.01, f32::NAN] {
            let result = Exposure::new(1, stops);
            assert!(matches!(result, Err(EditError::OutOfRange { .. })));
        }
        Ok(())
    }

    #[test]
    fn test_default_is_the_newest_version_and_valid() {
        let default = Exposure::default();
        assert_eq!(Exposure::VERSIONS.last(), Some(&default.version()));
        assert_eq!(Exposure::new(1, 0.0), Ok(default));
    }

    #[test]
    fn test_apply_multiplies_light() -> Result<(), Box<dyn Error>> {
        for (stops, gain) in [(1.0, 2.0), (-2.0, 0.25), (5.0, 32.0), (1.5, 2.828_427)] {
            let edited = Exposure::new(1, stops)?.apply(image()?, &Workers::all())?;
            for (pixel, before) in edited.pixels().iter().zip(LINEAR) {
                let size = before.iter().fold(1.0_f32, |size, v| size.max(v.abs()));
                for (value, before) in srgb_from_oklab(*pixel).iter().zip(before) {
                    let error = (value - gain * before).abs();
                    assert!(error < 1e-5 * gain * size, "{value}, not {gain} x {before}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_apply_changes_nothing_at_0() -> Result<(), Box<dyn Error>> {
        assert_eq!(
            Exposure::default().apply(image()?, &Workers::all())?,
            image()?
        );
        Ok(())
    }

    #[test]
    fn test_apply_can_be_undone_with_highlights_above_white() -> Result<(), Box<dyn Error>> {
        for stops in [0.33, 1.0, 5.0] {
            let lowered = Exposure::new(1, -stops)?.apply(image()?, &Workers::all())?;
            let raised = Exposure::new(1, stops)?.apply(lowered, &Workers::all())?;
            for (after, before) in raised.pixels().iter().zip(image()?.pixels()) {
                for (after, before) in after.iter().zip(before) {
                    let error = (after - before).abs();
                    assert!(error <= 5e-7 * before.abs(), "{after}, not {before}");
                }
            }
        }
        Ok(())
    }
}
