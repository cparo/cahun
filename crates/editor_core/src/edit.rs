//! The edit chain: what is done to a photo after the sensor stage, in order.
//!
//! An edit of a new kind gets a module with its settings, versions and processing, and a place in
//! [`EditKind`].

use crate::error::Abandoned;
use crate::exposure::Exposure;
use crate::image::{Image, Oklab};
use crate::sharpening::Sharpening;
use crate::tone_curve::ToneCurve;
use crate::workers::Workers;

/// What an edit does, with its version and settings. These are always valid: each kind checks them
/// when it is made.
#[derive(Debug, Clone, PartialEq)]
pub enum EditKind {
    /// Makes the whole image brighter or darker.
    Exposure(Exposure),
    /// Sets the output lightness for each input lightness.
    ToneCurve(ToneCurve),
    /// Makes fine and larger detail stand out more.
    Sharpening(Sharpening),
}

impl EditKind {
    /// Applies the edit. Each pixel of `image` is `reduction` pixels of the full-size image wide and high: 1, except
    /// in a quick preview.
    pub(crate) fn apply(
        &self,
        image: Image<Oklab>,
        reduction: f32,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        match self {
            Self::Exposure(exposure) => exposure.apply(image, workers),
            Self::ToneCurve(curve) => curve.apply(image, workers),
            Self::Sharpening(sharpening) => sharpening.apply(image, reduction, workers),
        }
    }

    /// How far the edit looks: a pixel of the result depends on no pixel of the image further away than this, across
    /// or down. So a part of the image gives exactly the same pixels as the whole, except for those closer than this to
    /// an edge where the image goes on. It must not depend on the settings that a control moves.
    pub(crate) fn margin(&self, reduction: f32) -> usize {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) => 0,
            Self::Sharpening(_) => Sharpening::margin(reduction),
        }
    }

    /// Whether the settings are such that the edit gives every image back as it was, to the bit.
    fn changes_nothing(&self) -> bool {
        match self {
            Self::Exposure(exposure) => exposure.stops() == 0.0,
            Self::ToneCurve(curve) => curve.changes_nothing(),
            Self::Sharpening(sharpening) => sharpening.settings().amount == 0.0,
        }
    }
}

/// One entry in an edit chain.
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    /// What the edit does.
    pub kind: EditKind,
    /// Whether it is applied. An edit that is not enabled keeps its place and settings, but the image
    /// is as if it were absent.
    pub enabled: bool,
}

impl Edit {
    /// An enabled edit.
    pub fn new(kind: EditKind) -> Self {
        Self {
            kind,
            enabled: true,
        }
    }

    /// Whether the image after the edit can be another than before it. It is the same after one that is not enabled,
    /// and after one whose settings change nothing.
    pub fn has_effect(&self) -> bool {
        self.enabled && !self.kind.changes_nothing()
    }
}

/// The ordered edits applied to one photo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EditChain {
    /// The edits, first applied first.
    pub edits: Vec<Edit>,
}

impl EditChain {
    /// The most edits that a chain may have.
    pub const MAX_EDITS: usize = 1000;

    /// The chain a photo opens with when no preset is applied, given how many stops above white its file
    /// can record.
    pub fn starting(highlight_room: f32) -> Self {
        let curve = ToneCurve::starting(highlight_room);
        Self {
            edits: vec![
                Edit::new(EditKind::Exposure(Exposure::default())),
                Edit::new(EditKind::ToneCurve(curve)),
            ],
        }
    }

    /// Applies every enabled edit to the sensor stage's image, in order.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn apply(&self, image: Image<Oklab>, workers: &Workers) -> Result<Image<Oklab>, Abandoned> {
        let mut enabled = self.edits.iter().filter(|edit| edit.enabled);
        enabled.try_fold(image, |image, edit| edit.kind.apply(image, 1.0, workers))
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::sharpening::SharpeningSettings;

    fn exposure(stops: f32) -> Result<Edit, Box<dyn Error>> {
        Ok(Edit::new(EditKind::Exposure(Exposure::new(1, stops)?)))
    }

    fn image() -> Result<Image<Oklab>, Box<dyn Error>> {
        let pixels = vec![[0.5, 0.1, -0.1], [1.5, 0.0, 0.2]];
        Ok(Image::new(2, pixels).ok_or("no image")?)
    }

    #[test]
    fn test_apply_uses_every_edit() -> Result<(), Box<dyn Error>> {
        let chain = EditChain {
            edits: vec![exposure(3.0)?, exposure(-3.0)?, exposure(3.0)?],
        };
        let edited = chain.apply(image()?, &Workers::all())?;
        assert_eq!(edited.pixels(), [[1.0, 0.2, -0.2], [3.0, 0.0, 0.4]]);
        Ok(())
    }

    #[test]
    fn test_apply_treats_a_skipped_edit_as_absent() -> Result<(), Box<dyn Error>> {
        let with = |enabled| -> Result<EditChain, Box<dyn Error>> {
            let middle = Edit {
                enabled,
                ..exposure(2.0)?
            };
            Ok(EditChain {
                edits: vec![exposure(0.7)?, middle, exposure(-0.4)?],
            })
        };
        let without = EditChain {
            edits: vec![exposure(0.7)?, exposure(-0.4)?],
        };
        assert_eq!(
            with(false)?.apply(image()?, &Workers::all())?,
            without.apply(image()?, &Workers::all())?
        );
        assert_ne!(
            with(true)?.apply(image()?, &Workers::all())?,
            without.apply(image()?, &Workers::all())?
        );
        Ok(())
    }

    #[test]
    fn test_has_effect_is_false_only_where_the_image_stays_the_same() -> Result<(), Box<dyn Error>>
    {
        let sharpening = |amount| {
            let settings = SharpeningSettings {
                amount,
                ..SharpeningSettings::default()
            };
            Sharpening::new(1, settings).map(|edit| Edit::new(EditKind::Sharpening(edit)))
        };
        let curve = |curve| Edit::new(EditKind::ToneCurve(curve));
        let skipped = Edit {
            enabled: false,
            ..exposure(1.0)?
        };
        for (edit, expected) in [
            (exposure(0.0)?, false),
            (exposure(0.01)?, true),
            (exposure(-5.0)?, true),
            (curve(ToneCurve::default()), false),
            (curve(ToneCurve::starting(0.72)), true),
            (sharpening(0.0)?, false),
            (sharpening(0.05)?, true),
            (skipped, false),
        ] {
            assert_eq!(edit.has_effect(), expected, "{edit:?}");
            let chain = EditChain { edits: vec![edit] };
            let is_changed = chain.apply(image()?, &Workers::all())? != image()?;
            assert_eq!(is_changed, expected, "{chain:?}");
        }
        Ok(())
    }

    #[test]
    fn test_apply_sharpens() -> Result<(), Box<dyn Error>> {
        let chain = EditChain {
            edits: vec![Edit::new(EditKind::Sharpening(Sharpening::default()))],
        };
        let edited = chain.apply(image()?, &Workers::all())?;
        let [dark, bright] = [edited.pixels()[0][0], edited.pixels()[1][0]];
        assert!(dark < 0.5 && bright > 1.5, "{dark} and {bright}");
        Ok(())
    }

    #[test]
    fn test_starting_chain_is_exposure_at_0_and_then_a_curve() -> Result<(), Box<dyn Error>> {
        let edits = [0.72, 1.72].map(|room| {
            let curve = EditKind::ToneCurve(ToneCurve::starting(room));
            (
                EditChain::starting(room).edits,
                vec![exposure(0.0), Ok(Edit::new(curve))],
            )
        });
        for (found, expected) in edits {
            let expected: Result<Vec<Edit>, _> = expected.into_iter().collect();
            assert_eq!(found, expected?);
        }
        assert_eq!(
            EditChain::default().apply(image()?, &Workers::all())?,
            image()?
        );
        Ok(())
    }
}
