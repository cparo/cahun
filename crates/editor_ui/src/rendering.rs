//! What the previews of an open photo are calculated from, and the calculating. It takes too long for the window's
//! thread, so `work` runs it on others.
//!
//! An exact preview never uses the images kept for quick ones, so it is the same whichever of those there are.

use std::sync::Arc;

use editor_core::Abandoned;
use editor_core::develop::SensorStage;
use editor_core::edit::EditChain;
use editor_core::histogram::Histogram;
use editor_core::image::{Image, LinearSrgb};
use editor_core::preview::{KeptImages, KeptStage, Quick};
use editor_core::sensor::SensorValues;
use editor_core::state::{State, Step};
use editor_core::workers::Workers;

use crate::picture::Picture;
use crate::previews::{Size, View};

/// Everything that changes how a photo looks.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// The settings of the sensor stage.
    pub sensor_stage: SensorStage,
    /// The edits after it.
    pub chain: EditChain,
}

impl From<&State> for Look {
    fn from(state: &State) -> Self {
        Self {
            sensor_stage: state.sensor_stage,
            chain: state.chain.clone(),
        }
    }
}

impl Look {
    /// Gives this state this look, and leaves the rest of it as it is.
    pub fn put_into(self, state: &mut State) {
        state.sensor_stage = self.sensor_stage;
        state.chain = self.chain;
    }
}

/// The width and height in which the strip's pictures fit, in pixels.
pub const STEP_PICTURE: Size = (240, 160);

/// Small pictures of the image after each step, for the strip, and the histograms that are shown behind tone curves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPictures {
    sensor_stage: Arc<Picture>,
    /// Those after each edit that is not skipped.
    edits: Vec<Arc<Picture>>,
    /// The lightness of the image after this many such edits, where a tone curve follows.
    histograms: Vec<(usize, Histogram)>,
}

impl StepPictures {
    /// The picture after this many edits that are not skipped. If the chain has become longer since the pictures
    /// were made, the last of them.
    pub fn after(&self, edits: usize) -> &Arc<Picture> {
        let last = edits.min(self.edits.len()).checked_sub(1);
        last.map_or(&self.sensor_stage, |last| &self.edits[last])
    }

    /// The lightness of the image that reaches a tone curve after this many edits that are not skipped. `None` if the
    /// chain had no curve there when this was made.
    ///
    /// Patent condition (ADR-0092, ADR-0142): this is only for the user to look at. No curve, point or suggestion may
    /// ever be derived from it.
    pub fn reaching(&self, edits: usize) -> Option<&Histogram> {
        let mut histograms = self.histograms.iter();
        let found = histograms.find(|(before, _)| *before == edits);
        found.map(|(_, histogram)| histogram)
    }

    /// How much memory the pictures and histograms take, in bytes.
    pub fn bytes(&self) -> usize {
        let pictures = self.edits.iter().chain([&self.sensor_stage]);
        let pictures: usize = pictures.map(|picture| picture.bytes().len()).sum();
        pictures + size_of_val(self.histograms.as_slice())
    }
}

/// A quick preview to make.
#[derive(Debug, Clone)]
pub struct QuickWork {
    /// What the raw file recorded.
    pub sensor: Arc<SensorValues>,
    /// What is kept of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The reduced images that are kept.
    pub kept: KeptImages,
    /// How the photo is to look.
    pub look: Look,
    /// The step that the user is adjusting.
    pub selected: Step,
    /// What is visible of the photo.
    pub view: View,
    /// Whether to calculate only half the width and height.
    pub is_half: bool,
    /// How much memory the reduced images may take, in bytes.
    pub room: usize,
}

/// A quick preview, with what to keep for the next.
#[derive(Debug, Clone)]
pub struct QuickDone {
    /// What to keep of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The reduced images to keep.
    pub kept: KeptImages,
    /// What to show.
    pub picture: Arc<Picture>,
}

impl QuickWork {
    /// Makes the quick preview. If there is no shortcut for it, the whole sensor stage runs first.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn run(self, workers: &Workers) -> Result<QuickDone, Abandoned> {
        let Self {
            sensor, look, view, ..
        } = self;
        let mut kept = self.kept;
        let stage = if self.stage.suits(&look.sensor_stage) {
            self.stage
        } else {
            Arc::new(KeptStage::develop(&sensor, &look.sensor_stage, workers)?)
        };
        let quick = Quick {
            sensor_stage: &look.sensor_stage,
            chain: &look.chain,
            selected: self.selected,
            size: view.photo(),
            part: view.part,
            is_half: self.is_half,
        };
        let image = kept.render(&stage, &quick, self.room, workers)?;
        Ok(QuickDone {
            picture: Arc::new(Picture::quick(&image, workers)?),
            stage,
            kept,
        })
    }
}

/// A finished image to make, and the exact preview from it.
#[derive(Debug, Clone)]
pub struct ExactWork {
    /// What the raw file recorded.
    pub sensor: Arc<SensorValues>,
    /// What is kept of the sensor stage, if anything.
    pub stage: Option<Arc<KeptStage>>,
    /// How the photo is to look.
    pub look: Look,
    /// The size of the preview, if there is room for one.
    pub size: Option<Size>,
}

/// A photo with all its edits at full size.
#[derive(Debug, Clone)]
pub struct Finished {
    /// What it was made with.
    pub look: Look,
    /// What to keep of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The finished image, in the colors that an export would have.
    pub image: Arc<Image<LinearSrgb>>,
    /// The exact preview, if there is room for one.
    pub picture: Option<Arc<Picture>>,
    /// The strip's pictures.
    pub steps: StepPictures,
}

impl ExactWork {
    /// Makes the finished image and its preview. The sensor stage runs again only if its settings have changed.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn run(self, workers: &Workers) -> Result<Finished, Abandoned> {
        let Self {
            sensor,
            stage,
            look,
            size,
        } = self;
        let stage = stage.filter(|stage| *stage.settings() == look.sensor_stage);
        let stage = match stage {
            Some(stage) => stage,
            None => Arc::new(KeptStage::develop(&sensor, &look.sensor_stage, workers)?),
        };
        let room = (STEP_PICTURE.0 as usize, STEP_PICTURE.1 as usize);
        let (image, steps) = stage.finish_with_steps(&look.chain, room, workers)?;
        let small = |image| Picture::whole(image, workers).map(Arc::new);
        let steps = StepPictures {
            sensor_stage: small(&steps.sensor_stage)?,
            edits: steps.edits.iter().map(small).collect::<Result<_, _>>()?,
            histograms: steps.histograms,
        };
        let picture = size.map(|size| Picture::new(&image, size, workers).map(Arc::new));
        Ok(Finished {
            look,
            stage,
            steps,
            picture: picture.transpose()?,
            image: Arc::new(image),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::color::fit_to_srgb;
    use editor_core::develop::{WhiteBalanceSetting, develop};
    use editor_core::edit::{Edit, EditKind};
    use editor_core::exposure::Exposure;
    use editor_core::hot_pixels::HotPixelFix;
    use editor_core::part::Part;
    use editor_core::sharpening::Sharpening;
    use editor_core::white_balance::ChosenLight;

    use super::*;
    use crate::state::tests::sensor;

    /// The starting chain with this exposure, and sharpening.
    fn look(stops: f32) -> Result<Look, Box<dyn Error>> {
        let mut look = Look::from(&State::starting(0.72));
        let exposure = EditKind::Exposure(Exposure::new(1, stops)?);
        look.chain.edits[0] = Edit::new(exposure);
        let sharpening = EditKind::Sharpening(Sharpening::default());
        look.chain.edits.push(Edit::new(sharpening));
        Ok(look)
    }

    /// The whole photo in the size that the tests show it with.
    fn whole() -> View {
        View {
            size: (6, 4),
            part: Part::whole((6, 4)),
        }
    }

    fn exact(look: &Look, stage: Option<Arc<KeptStage>>) -> Result<Finished, Box<dyn Error>> {
        let work = ExactWork {
            sensor: sensor()?,
            stage,
            look: look.clone(),
            size: Some((6, 4)),
        };
        Ok(work.run(&Workers::all())?)
    }

    #[test]
    fn test_exact_preview_is_the_export_reduced_whatever_was_kept() -> Result<(), Box<dyn Error>> {
        let (sensor, workers) = (sensor()?, Workers::all());
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let mut warmer = look(0.5)?;
        warmer.sensor_stage.white_balance = light;
        let first = exact(&look(0.0)?, None)?;
        for wanted in [look(0.5)?, warmer] {
            // As `cahun develop` does it.
            let developed = develop(&sensor, &wanted.sensor_stage, &workers)?;
            let edited = wanted.chain.apply(developed.image, &workers)?;
            let export = fit_to_srgb(edited, &workers)?;
            let expected = Picture::new(&export, (6, 4), &workers)?;
            for room in [0, 1000, usize::MAX] {
                let mut stage = Arc::clone(&first.stage);
                let mut kept = KeptImages::default();
                for stops in [1.0, -1.0, 0.5] {
                    let look = Look {
                        sensor_stage: wanted.sensor_stage,
                        ..look(stops)?
                    };
                    let quick = QuickWork {
                        sensor: Arc::clone(&sensor),
                        stage,
                        kept,
                        look,
                        selected: Step::Edit(0),
                        view: whole(),
                        is_half: stops < 0.0,
                        room,
                    };
                    let done = quick.run(&workers)?;
                    (stage, kept) = (done.stage, done.kept);
                }
                let finished = exact(&wanted, Some(stage))?;
                assert_eq!(*finished.image, export);
                assert_eq!(finished.picture.as_deref(), Some(&expected));
            }
        }
        Ok(())
    }

    #[test]
    fn test_quick_work_develops_again_only_without_a_shortcut() -> Result<(), Box<dyn Error>> {
        let stage = exact(&look(0.0)?, None)?.stage;
        let run = |look: Look| -> Result<QuickDone, Box<dyn Error>> {
            let quick = QuickWork {
                sensor: sensor()?,
                stage: Arc::clone(&stage),
                kept: KeptImages::default(),
                look,
                selected: Step::SensorStage,
                view: whole(),
                is_half: false,
                room: usize::MAX,
            };
            Ok(quick.run(&Workers::all())?)
        };
        let mut look = look(0.0)?;
        look.sensor_stage.white_balance = WhiteBalanceSetting::Light(ChosenLight::default());
        assert!(Arc::ptr_eq(&run(look.clone())?.stage, &stage));
        look.sensor_stage.hot_pixel_fix = HotPixelFix::new(1, false)?;
        let done = run(look.clone())?;
        assert_eq!(*done.stage.settings(), look.sensor_stage);
        assert_eq!(done.picture.size(), (6, 4));
        Ok(())
    }
}
