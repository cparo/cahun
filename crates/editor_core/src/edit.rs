//! The edit chain: what is done to a photo after the sensor stage, in order.
//!
//! An edit of a new kind gets a module with its settings, versions and processing, and a place in
//! [`EditKind`].

use crate::exposure::Exposure;
use crate::image::{Image, Oklab};

/// What an edit does, with its version and settings. These are always valid: each kind checks them
/// when it is made.
#[derive(Debug, Clone, PartialEq)]
pub enum EditKind {
    /// Makes the whole image brighter or darker.
    Exposure(Exposure),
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
}

/// The ordered edits applied to one photo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EditChain {
    /// The edits, first applied first.
    pub edits: Vec<Edit>,
}

impl EditChain {
    /// The chain a photo opens with when no preset is applied.
    pub fn starting() -> Self {
        Self {
            edits: vec![Edit::new(EditKind::Exposure(Exposure::default()))],
        }
    }

    /// Applies every enabled edit to the sensor stage's image, in order.
    pub fn apply(&self, image: Image<Oklab>) -> Image<Oklab> {
        let enabled = self.edits.iter().filter(|edit| edit.enabled);
        enabled.fold(image, |image, edit| match &edit.kind {
            EditKind::Exposure(exposure) => exposure.apply(image),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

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
        let edited = chain.apply(image()?);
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
        assert_eq!(with(false)?.apply(image()?), without.apply(image()?));
        assert_ne!(with(true)?.apply(image()?), without.apply(image()?));
        Ok(())
    }

    #[test]
    fn test_starting_chain_changes_nothing_yet() -> Result<(), Box<dyn Error>> {
        assert_eq!(EditChain::starting().apply(image()?), image()?);
        assert_eq!(EditChain::default().apply(image()?), image()?);
        Ok(())
    }
}
