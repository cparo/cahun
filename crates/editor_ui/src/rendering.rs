//! What the previews of an open photo are calculated from, and the calculating. It takes too long for the window's
//! thread, so `work` runs it on others.
//!
//! An exact preview never uses the images kept for quick ones, so it is the same whichever of those there are.

use std::sync::Arc;

use editor_core::Abandoned;
use editor_core::develop::SensorStage;
use editor_core::edit::{Edit, EditChain};
use editor_core::frame::{Frame, Framing};
use editor_core::histogram::Histogram;
use editor_core::image::{Image, LinearSrgb};
use editor_core::preview::{KeptImages, KeptStage, Quick};
use editor_core::sensor::SensorValues;
use editor_core::state::{State, Step};
use editor_core::workers::{RightOfWay, Workers};

use crate::picture::Picture;
use crate::previews::{Sides, Size, View};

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

    /// The frame that the finished image then has, in a photo with this framing.
    pub fn frame(&self, framing: &Framing) -> Frame {
        self.chain.frame(framing)
    }

    /// The look after this step, with the chain cut off there but the frame of the finished image. `None` if that is how the
    /// finished image looks as well, since no edit after the step has any effect but to set the frame.
    ///
    /// It leaves out the edits without effect, so that the same image always has the same look.
    pub fn after(&self, step: Step) -> Option<Self> {
        let first_after = match step {
            Step::SensorStage => 0,
            Step::Edit(at) => at + 1,
        };
        let mut after = self.chain.edits.iter().skip(first_after);
        let is_changed = after.any(|edit| edit.has_effect() && !edit.kind.sets_frame());
        is_changed.then(|| {
            let mut chain = self.chain.cut_off(step);
            chain.edits.retain(Edit::has_effect);
            Self {
                sensor_stage: self.sensor_stage,
                chain,
            }
        })
    }
}

/// The width and height in which the strip's pictures fit, in pixels.
pub const STEP_PICTURE: Size = (240, 160);

/// Small pictures of the image after each step, for the strip, and the histograms that are shown behind tone curves.
#[derive(Debug, Clone, PartialEq)]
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
    /// Goes before exports.
    pub right_of_way: RightOfWay,
}

/// A quick preview, with what to keep for the next.
#[derive(Debug, Clone)]
pub struct QuickDone {
    /// What to keep of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The reduced images to keep.
    pub kept: KeptImages,
    /// What to show.
    pub pictures: Sides<Arc<Picture>>,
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
        let _first = self.right_of_way.take();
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
        let sides = view.left.map(|left| [left, view.right]);
        let (right, left) = kept.render_sides(&stage, &quick, sides, self.room, workers)?;
        let frame = look.frame(stage.framing());
        let picture = |image| Picture::quick(image, frame, workers).map(Arc::new);
        Ok(QuickDone {
            pictures: Sides {
                left: left.as_ref().map(picture).transpose()?,
                right: picture(&right)?,
            },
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
    /// The step after which the image is to be on the left of the wipe, if that is to be made too.
    pub left: Option<Step>,
}

/// A photo with all its edits at full size.
#[derive(Debug, Clone)]
pub struct Finished {
    /// What it was made with.
    pub look: Look,
    /// What to keep of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The finished image, in the colors that an export would have and cut to its frame.
    pub image: Arc<Image<LinearSrgb>>,
    /// That frame.
    pub frame: Frame,
    /// The exact preview, if there is room for one.
    pub picture: Option<Arc<Picture>>,
    /// The left side of the wipe, if it was asked for and there is room.
    pub left: Option<Left>,
    /// The strip's pictures.
    pub steps: StepPictures,
}

/// The image after the selected step, for the left side of the wipe.
#[derive(Debug, Clone)]
pub struct Left {
    /// What the image was made with.
    pub look: Look,
    /// The image at full size. It was brought into sRGB in the same way as the finished one.
    pub image: Arc<Image<LinearSrgb>>,
    /// The exact preview of it.
    pub picture: Arc<Picture>,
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
            left,
        } = self;
        let stage = stage_for(&look, &sensor, stage, workers)?;
        let room = (STEP_PICTURE.0 as usize, STEP_PICTURE.1 as usize);
        let made = stage.finish_with_steps(&look.chain, left, room, workers)?;
        let (image, steps) = (made.image, made.pictures);
        let small = |image: &Image<LinearSrgb>, frame: Frame| {
            Picture::whole(image, frame, workers).map(Arc::new)
        };
        let frames = look.chain.frames(stage.framing());
        let frames = look.chain.edits.iter().zip(frames);
        let frames = frames.filter_map(|(edit, frame)| edit.enabled.then_some(frame));
        let edits = steps.edits.iter().zip(frames);
        let steps = StepPictures {
            sensor_stage: small(&steps.sensor_stage, Frame::whole(stage.framing().size()))?,
            edits: edits
                .map(|(image, frame)| small(image, frame))
                .collect::<Result<_, _>>()?,
            histograms: steps.histograms,
        };
        let frame = look.frame(stage.framing());
        let picture = size.map(|size| Picture::new(&image, size, frame, workers).map(Arc::new));
        let left_look = left.and_then(|step| look.after(step));
        let left = match (left_look, made.after_step, size) {
            (Some(look), Some(image), Some(size)) => Some(Left {
                look,
                picture: Arc::new(Picture::new(&image, size, frame, workers)?),
                image: Arc::new(image),
            }),
            _ => None,
        };
        Ok(Finished {
            look,
            stage,
            steps,
            picture: picture.transpose()?,
            left,
            image: Arc::new(image),
            frame,
        })
    }
}

/// What is kept of the sensor stage for this look. It runs again only if its settings have changed.
fn stage_for(
    look: &Look,
    sensor: &SensorValues,
    kept: Option<Arc<KeptStage>>,
    workers: &Workers,
) -> Result<Arc<KeptStage>, Abandoned> {
    match kept.filter(|stage| *stage.settings() == look.sensor_stage) {
        Some(stage) => Ok(stage),
        None => KeptStage::develop(sensor, &look.sensor_stage, workers).map(Arc::new),
    }
}

/// The left side of the wipe to make, for a finished image that there is already.
#[derive(Debug, Clone)]
pub struct LeftWork {
    /// What the raw file recorded.
    pub sensor: Arc<SensorValues>,
    /// What is kept of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// How the image after the selected step looks ([`Look::after`]).
    pub look: Look,
    /// The full-size image with that look, if it is kept.
    pub image: Option<Arc<Image<LinearSrgb>>>,
    /// The size of the preview.
    pub size: Size,
}

/// The left side of the wipe, with what to keep of the sensor stage.
#[derive(Debug, Clone)]
pub struct LeftDone {
    /// What to keep of the sensor stage.
    pub stage: Arc<KeptStage>,
    /// The left side.
    pub left: Left,
}

impl LeftWork {
    /// Makes the left side. Only what is not kept is calculated.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn run(self, workers: &Workers) -> Result<LeftDone, Abandoned> {
        let (look, mut stage) = (self.look, self.stage);
        let image = match self.image {
            Some(image) => image,
            None => {
                stage = stage_for(&look, &self.sensor, Some(stage), workers)?;
                Arc::new(stage.finish(&look.chain, workers)?)
            }
        };
        let frame = look.frame(stage.framing());
        let picture = Arc::new(Picture::new(&image, self.size, frame, workers)?);
        let left = Left {
            look,
            image,
            picture,
        };
        Ok(LeftDone { stage, left })
    }
}

/// An exact preview to make from a finished image that there is already.
#[derive(Debug, Clone)]
pub struct ReduceWork {
    /// The finished image.
    pub image: Arc<Image<LinearSrgb>>,
    /// Its frame.
    pub frame: Frame,
    /// The size of the preview.
    pub size: Size,
    /// The left side of the wipe, if that is to be made too.
    pub left: Option<LeftWork>,
}

/// An exact preview with the left side of the wipe, if that was asked for.
#[derive(Debug, Clone)]
pub struct Reduced {
    /// The exact preview.
    pub picture: Arc<Picture>,
    /// The left side.
    pub left: Option<LeftDone>,
}

impl ReduceWork {
    /// Makes the preview.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn run(self, workers: &Workers) -> Result<Reduced, Abandoned> {
        Ok(Reduced {
            picture: Arc::new(Picture::new(&self.image, self.size, self.frame, workers)?),
            left: self.left.map(|left| left.run(workers)).transpose()?,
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
        View::new((6, 4), Part::whole((6, 4)))
    }

    fn exact(look: &Look, stage: Option<Arc<KeptStage>>) -> Result<Finished, Box<dyn Error>> {
        let work = ExactWork {
            sensor: sensor()?,
            stage,
            look: look.clone(),
            size: Some((6, 4)),
            left: None,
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
            let export = fit_to_srgb(edited.cut(&workers)?, &workers)?;
            let expected = Picture::new(&export, (6, 4), Frame::whole((12, 8)), &workers)?;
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
                        right_of_way: RightOfWay::default(),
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
                right_of_way: RightOfWay::default(),
            };
            Ok(quick.run(&Workers::all())?)
        };
        let mut look = look(0.0)?;
        look.sensor_stage.white_balance = WhiteBalanceSetting::Light(ChosenLight::default());
        assert!(Arc::ptr_eq(&run(look.clone())?.stage, &stage));
        look.sensor_stage.hot_pixel_fix = HotPixelFix::new(1, false)?;
        let done = run(look.clone())?;
        assert_eq!(*done.stage.settings(), look.sensor_stage);
        assert_eq!(done.pictures.right.size(), (6, 4));
        Ok(())
    }

    #[test]
    fn test_after_is_none_exactly_if_the_finished_image_looks_the_same()
    -> Result<(), Box<dyn Error>> {
        let whole = look(0.0)?;
        let edits = &whole.chain.edits;
        let after = |look: &Look, step| look.after(step).map(|look| look.chain.edits);
        // The exposure is at 0, so it changes nothing.
        assert_eq!(after(&whole, Step::SensorStage), Some(vec![]));
        assert_eq!(after(&whole, Step::Edit(0)), Some(vec![]));
        assert_eq!(after(&whole, Step::Edit(1)), Some(vec![edits[1].clone()]));
        assert_eq!(after(&whole, Step::Edit(2)), None);
        // With sharpening skipped, the curve is the last that counts.
        let mut skipped = whole.clone();
        skipped.chain.edits[2].enabled = false;
        assert_eq!(after(&skipped, Step::Edit(1)), None);
        assert_eq!(after(&skipped, Step::SensorStage), Some(vec![]));
        skipped.chain.edits[1].enabled = false;
        assert_eq!(after(&skipped, Step::SensorStage), None);
        // Brighter, the same edit counts.
        assert_eq!(
            look(0.5)?
                .after(Step::SensorStage)
                .map(|look| look.chain.edits.len()),
            Some(0)
        );
        assert_eq!(
            after(&look(0.5)?, Step::Edit(0)).map(|edits| edits.len()),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn test_left_side_is_the_same_however_it_is_made() -> Result<(), Box<dyn Error>> {
        let (look, workers) = (look(0.5)?, Workers::all());
        for step in [Step::SensorStage, Step::Edit(0), Step::Edit(1)] {
            let cut = look.after(step).ok_or("nothing follows")?;
            let expected = exact(&cut, None)?;
            let work = ExactWork {
                sensor: sensor()?,
                stage: None,
                look: look.clone(),
                size: Some((6, 4)),
                left: Some(step),
            };
            let whole = work.run(&workers)?;
            let together = whole.left.ok_or("no left side")?;
            assert_eq!(together.look, cut);
            // A sensor stage with other settings than the look needs does not change it.
            let mut other = cut.clone();
            other.sensor_stage.hot_pixel_fix = HotPixelFix::new(1, false)?;
            let other = exact(&other, None)?.stage;
            for (stage, image) in [
                (Arc::clone(&whole.stage), None),
                (Arc::clone(&other), None),
                (other, Some(Arc::clone(&together.image))),
            ] {
                let is_kept = image.is_some();
                let work = ReduceWork {
                    image: Arc::clone(&whole.image),
                    frame: whole.frame,
                    size: (6, 4),
                    left: Some(LeftWork {
                        sensor: sensor()?,
                        stage,
                        look: cut.clone(),
                        image,
                        size: (6, 4),
                    }),
                };
                let reduced = work.run(&workers)?;
                assert_eq!(Some(reduced.picture), whole.picture);
                let done = reduced.left.ok_or("no left side")?;
                assert_eq!(done.left.image, expected.image);
                assert_eq!(Some(done.left.picture), expected.picture);
                // The one that is kept needs no sensor stage.
                let has_settings = *done.stage.settings() == cut.sensor_stage;
                assert_eq!(has_settings, !is_kept);
            }
            assert_eq!(together.image, expected.image);
            assert_eq!(Some(together.picture), expected.picture);
        }
        Ok(())
    }
}
