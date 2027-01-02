//! The images that are kept for an open photo, and the quick previews that are made from them.
//!
//! An exact preview is the finished image, as [`KeptStage::finish`] gives it, and then reduced. A quick one starts
//! from an image that is already reduced, so it is only close to that. It has a type of its own, [`QuickImage`], and
//! so can never be exported.

use std::sync::Arc;

use crate::color::{fit_to_srgb, srgb_from_oklab, to_oklab};
use crate::develop::{SensorStage, Warning, camera_colors, finish, retint};
use crate::edit::{EditChain, EditKind};
use crate::error::Abandoned;
use crate::image::{Image, LinearCamera, LinearSrgb, Oklab};
use crate::reduce::{average_as, fitted_size, reduce, reduce_as};
use crate::sensor::{Calibration, SensorValues, Turn};
use crate::state::Step;
use crate::workers::Workers;

/// What the sensor stage gives at full size, kept so that a change to an edit does not need that stage again.
#[derive(Debug)]
pub struct KeptStage {
    settings: SensorStage,
    calibration: Calibration,
    /// The demosaiced camera colors. No value is limited, and the image is not turned upright.
    camera: Image<LinearCamera>,
    /// The upright image, for edits to work on.
    image: Image<Oklab>,
    warnings: Vec<Warning>,
}

impl KeptStage {
    /// Turns sensor values into images with these settings. Edits get the same image as from
    /// [`develop`](crate::develop::develop).
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn develop(
        sensor: &SensorValues,
        settings: &SensorStage,
        workers: &Workers,
    ) -> Result<Self, Abandoned> {
        let calibration = *sensor.calibration();
        let (camera, warnings) = camera_colors(sensor, settings, workers)?;
        let copy = camera.copied(workers)?;
        Ok(Self {
            settings: *settings,
            calibration,
            image: finish(copy, &calibration, settings.white_balance, workers)?,
            camera,
            warnings,
        })
    }

    /// The settings that it was made with.
    pub fn settings(&self) -> &SensorStage {
        &self.settings
    }

    /// What to tell the user, in the order of the stage's steps.
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// How much memory the images take, in bytes.
    pub fn bytes(&self) -> usize {
        self.camera.bytes() + self.image.bytes()
    }

    /// Whether a quick preview with these settings can be made from it: they differ in white balance at most.
    pub fn suits(&self, settings: &SensorStage) -> bool {
        let same_light = SensorStage {
            white_balance: self.settings.white_balance,
            ..*settings
        };
        same_light == self.settings
    }

    /// The finished image with these edits, at full size and in the colors that an export has.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn finish(
        &self,
        chain: &EditChain,
        workers: &Workers,
    ) -> Result<Image<LinearSrgb>, Abandoned> {
        fit_to_srgb(chain.apply(self.image.copied(workers)?, workers)?, workers)
    }

    /// The same finished image, together with a small picture of the image after each step. Each picture is made by
    /// averaging the full-size image, and is as large as fits in `room`, a width and a height.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn finish_with_steps(
        &self,
        chain: &EditChain,
        room: (usize, usize),
        workers: &Workers,
    ) -> Result<(Image<LinearSrgb>, StepPictures), Abandoned> {
        let size = fitted_size((self.image.width(), self.image.height()), room);
        let picture = |image: &Image<Oklab>| -> Result<Image<LinearSrgb>, Abandoned> {
            let small: Image<LinearSrgb> = average_as(image, srgb_from_oklab, size, workers)?;
            fit_to_srgb(to_oklab(small, workers)?, workers)
        };
        let sensor_stage = picture(&self.image)?;
        let mut image = self.image.copied(workers)?;
        let mut edits = Vec::new();
        for edit in enabled(&chain.edits) {
            image = edit.apply(image, 1.0, workers)?;
            edits.push(picture(&image)?);
        }
        let pictures = StepPictures {
            sensor_stage,
            edits,
        };
        Ok((fit_to_srgb(image, workers)?, pictures))
    }

    /// The camera colors reduced so that they have this width and height once they are upright.
    fn reduced_camera(
        &self,
        (width, height): (usize, usize),
        workers: &Workers,
    ) -> Result<Image<LinearCamera>, Abandoned> {
        let (width, height) = match self.calibration.turn {
            Turn::None | Turn::Half => (width, height),
            Turn::Clockwise | Turn::Counterclockwise => (height, width),
        };
        reduce(&self.camera, width, height, workers)
    }

    /// The image that edits work on, reduced to this width and height.
    fn reduced_image(
        &self,
        size: (usize, usize),
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        let linear: Image<LinearSrgb> = reduce_as(&self.image, srgb_from_oklab, size, workers)?;
        to_oklab(linear, workers)
    }

    /// How many of the full-size image's pixels one pixel of an image of this size is wide and high.
    fn reduction(&self, (width, height): (usize, usize)) -> f32 {
        let pixels = self.image.pixels().len() as f64 / (width * height) as f64;
        pixels.sqrt() as f32
    }
}

/// Small pictures of the image after each step, in the colors of linear sRGB from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct StepPictures {
    /// The image after the sensor stage.
    pub sensor_stage: Image<LinearSrgb>,
    /// The image after each edit that is not skipped.
    pub edits: Vec<Image<LinearSrgb>>,
}

/// A quick preview, in the colors of linear sRGB from 0 to 1. It is only close to the finished image, and so it can
/// be shown but not exported:
///
/// ```compile_fail,E0308
/// use editor_core::color::encode_srgb;
/// use editor_core::preview::QuickImage;
/// use editor_core::workers::Workers;
///
/// fn export(quick: QuickImage) {
///     let _ = encode_srgb(quick, &Workers::all());
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct QuickImage(Image<LinearSrgb>);

impl QuickImage {
    /// The number of pixels in a row.
    pub fn width(&self) -> usize {
        self.0.width()
    }

    /// The number of rows.
    pub fn height(&self) -> usize {
        self.0.height()
    }

    /// The pixels, row by row from the top left.
    pub fn pixels(&self) -> &[[f32; 3]] {
        self.0.pixels()
    }
}

/// What a quick preview is to show.
#[derive(Debug, Clone, Copy)]
pub struct Quick<'a> {
    /// The settings of the sensor stage. Only the white balance may differ from that of the [`KeptStage`]
    /// ([`KeptStage::suits`]).
    pub sensor_stage: &'a SensorStage,
    /// The edits.
    pub chain: &'a EditChain,
    /// The step that the user is adjusting.
    pub selected: Step,
    /// The width and height that the photo is shown with, both from 1 to those of the finished image.
    pub size: (usize, usize),
    /// Whether to calculate only half the width and height.
    pub is_half: bool,
}

impl Quick<'_> {
    /// The width and height to calculate.
    fn calculated_size(&self) -> (usize, usize) {
        if self.is_half {
            half(self.size)
        } else {
            self.size
        }
    }

    /// The edits that are not skipped.
    fn edits(&self) -> impl Iterator<Item = &EditKind> {
        enabled(&self.chain.edits)
    }

    /// The place along the chain of the image that the selected step starts from.
    fn place(&self) -> Place {
        match self.selected {
            Step::SensorStage => Place::CAMERA,
            Step::Edit(at) => {
                let before = self.chain.edits.get(..at).unwrap_or(&self.chain.edits);
                Place::after(enabled(before).count())
            }
        }
    }
}

/// Those of the edits that are not skipped.
fn enabled(edits: &[crate::edit::Edit]) -> impl Iterator<Item = &EditKind> {
    edits
        .iter()
        .filter(|edit| edit.enabled)
        .map(|edit| &edit.kind)
}

/// Half the width and height, and at least one pixel.
fn half((width, height): (usize, usize)) -> (usize, usize) {
    ((width / 2).max(1), (height / 2).max(1))
}

/// A place along the chain, where there is an image between two steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Place(usize);

impl Place {
    /// Before the white balance, in camera colors.
    const CAMERA: Self = Self(0);

    /// After this many edits.
    fn after(edits: usize) -> Self {
        Self(edits + 1)
    }

    /// How many steps lie between two places.
    fn distance(self, other: Self) -> usize {
        self.0.abs_diff(other.0)
    }
}

/// The reduced images kept along the chain of an open photo, for its quick previews. Each is what calculating it
/// again would give, so dropping any of them only costs time.
///
/// A copy shares the images.
#[derive(Debug, Clone, Default)]
pub struct KeptImages {
    images: Vec<KeptImage>,
    /// Where the step starts that the user is adjusting.
    selected: Place,
}

/// A reduced image, with all that it depends on.
#[derive(Debug, Clone)]
struct KeptImage {
    /// The settings of the [`KeptStage`] that it was made from.
    from: SensorStage,
    size: (usize, usize),
    content: Content,
}

#[derive(Debug, Clone)]
enum Content {
    /// Camera colors with the white balance that they were demosaiced with. No value is limited.
    Camera(Arc<Image<LinearCamera>>),
    /// The image after the sensor stage with these settings, and after these edits.
    Edited(SensorStage, Vec<EditKind>, Arc<Image<Oklab>>),
}

impl KeptImage {
    fn bytes(&self) -> usize {
        match &self.content {
            Content::Camera(image) => image.bytes(),
            Content::Edited(_, _, image) => image.bytes(),
        }
    }

    fn place(&self) -> Place {
        match &self.content {
            Content::Camera(_) => Place::CAMERA,
            Content::Edited(_, edits, _) => Place::after(edits.len()),
        }
    }

    /// Whether this quick preview could start from it, at its full size or at half.
    fn is_useful(&self, quick: &Quick<'_>, stage: &KeptStage) -> bool {
        let is_current = self.from == stage.settings;
        is_current
            && [quick.size, half(quick.size)].contains(&self.size)
            && match &self.content {
                Content::Camera(_) => true,
                Content::Edited(settings, edits, _) => {
                    let mut next = quick.edits();
                    settings == quick.sensor_stage
                        && edits.iter().all(|edit| next.next() == Some(edit))
                }
            }
    }
}

impl KeptImages {
    /// How much memory the images take, in bytes.
    pub fn bytes(&self) -> usize {
        self.images.iter().map(KeptImage::bytes).sum()
    }

    /// Drops images until the rest take at most `room` bytes, those furthest from the selected step first.
    pub fn limit_to(&mut self, room: usize) {
        while self.bytes() > room {
            let Some(furthest) = self.furthest() else {
                return;
            };
            self.images.swap_remove(furthest);
        }
    }

    /// Makes a quick preview from what is kept, and keeps the images that the next one can start from as long as
    /// the selected step stays the same. All that is kept then takes at most `room` bytes.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn render(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        room: usize,
        workers: &Workers,
    ) -> Result<QuickImage, Abandoned> {
        self.selected = quick.place();
        self.images.retain(|image| image.is_useful(quick, stage));
        let size = quick.calculated_size();
        let (mut image, done) = match self.longest(size) {
            Some((image, done)) => (image.copied(workers)?, done),
            None => {
                let image = self.sensor_stage(stage, quick, room, workers)?;
                self.keep_edited(stage, quick, 0, &image, room, workers)?;
                (image, 0)
            }
        };
        let reduction = stage.reduction(size);
        for (number, edit) in quick.edits().enumerate().skip(done) {
            image = edit.apply(image, reduction, workers)?;
            self.keep_edited(stage, quick, number + 1, &image, room, workers)?;
        }
        fit_to_srgb(image, workers).map(QuickImage)
    }

    /// The image of this size after the most edits, and how many those are. Only images that are useful may be left.
    fn longest(&self, size: (usize, usize)) -> Option<(&Image<Oklab>, usize)> {
        let images = self.images.iter().filter(|image| image.size == size);
        let edited = images.filter_map(|image| match &image.content {
            Content::Edited(_, edits, image) => Some((&**image, edits.len())),
            Content::Camera(_) => None,
        });
        edited.max_by_key(|(_, edits)| *edits)
    }

    /// The reduced image after the sensor stage.
    fn sensor_stage(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        room: usize,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        let size = quick.calculated_size();
        if stage.settings == *quick.sensor_stage {
            return stage.reduced_image(size, workers);
        }
        let camera = self.images.iter().find_map(|image| match &image.content {
            Content::Camera(camera) if image.size == size => Some(Arc::clone(camera)),
            _ => None,
        });
        let camera = match camera {
            Some(camera) => camera,
            None => {
                let camera = Arc::new(stage.reduced_camera(size, workers)?);
                self.keep(stage, size, Content::Camera(Arc::clone(&camera)), room);
                camera
            }
        };
        let to = quick.sensor_stage.white_balance;
        let from = stage.settings.white_balance;
        let camera = camera.copied(workers)?;
        let camera = retint(camera, &stage.calibration, from, to, workers)?;
        finish(camera, &stage.calibration, to, workers)
    }

    /// Keeps the image after this many edits, if adjusting the selected step leaves it as it is.
    fn keep_edited(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        edits: usize,
        image: &Image<Oklab>,
        room: usize,
        workers: &Workers,
    ) -> Result<(), Abandoned> {
        if Place::after(edits).0 > self.selected.0 {
            return Ok(());
        }
        let done = quick.edits().take(edits).cloned().collect();
        let image = Arc::new(image.copied(workers)?);
        let content = Content::Edited(*quick.sensor_stage, done, image);
        self.keep(stage, quick.calculated_size(), content, room);
        Ok(())
    }

    /// Keeps an image, unless it is the first to drop.
    fn keep(&mut self, stage: &KeptStage, size: (usize, usize), content: Content, room: usize) {
        self.images.push(KeptImage {
            from: stage.settings,
            size,
            content,
        });
        self.limit_to(room);
    }

    /// Which image to drop first: the one furthest from the selected step, and of several the oldest.
    fn furthest(&self) -> Option<usize> {
        let distances = self.images.iter().enumerate();
        let distances = distances.map(|(at, image)| (image.place().distance(self.selected), at));
        distances
            .max_by_key(|(distance, at)| (*distance, std::cmp::Reverse(*at)))
            .map(|(_, at)| at)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::develop::{WhiteBalanceSetting, develop};
    use crate::edit::Edit;
    use crate::exposure::Exposure;
    use crate::hot_pixels::HotPixelFix;
    use crate::sensor::Crop;
    use crate::sensor::tests::{calibration, x_trans};
    use crate::sharpening::Sharpening;
    use crate::white_balance::ChosenLight;
    use crate::workers::AbandonSwitch;

    const SIZE: (usize, usize) = (30, 20);

    /// The memory that one image of [`SIZE`] takes.
    const ONE: usize = 30 * 20 * 12;

    /// A photo of 90 x 60 pixels with smooth colors and a few edges.
    fn sensor(turn: Turn) -> Result<SensorValues, crate::SensorError> {
        let (width, height) = match turn {
            Turn::None | Turn::Half => (90, 60),
            Turn::Clockwise | Turn::Counterclockwise => (60, 90),
        };
        let crop = Crop {
            top: 0,
            left: 0,
            width,
            height,
        };
        let calibration = Calibration {
            layout: x_trans()?,
            turn,
            ..calibration()?
        };
        let values = (0..width * height).map(|at| {
            let (row, column) = (at / width, at % width);
            let bright = if (row / 20 + column / 20) % 2 == 0 {
                1500
            } else {
                0
            };
            (1300 + 20 * row + 10 * column + bright) as u16
        });
        SensorValues::new(values.collect(), width, crop, calibration)
    }

    fn settings() -> Result<SensorStage, crate::EditError> {
        Ok(SensorStage {
            hot_pixel_fix: HotPixelFix::new(1, false)?,
            ..SensorStage::default()
        })
    }

    fn kept_stage() -> Result<KeptStage, Box<dyn Error>> {
        let sensor = sensor(Turn::None)?;
        Ok(KeptStage::develop(&sensor, &settings()?, &Workers::all())?)
    }

    fn exposure(stops: f32) -> Result<Edit, crate::EditError> {
        Ok(Edit::new(EditKind::Exposure(Exposure::new(1, stops)?)))
    }

    /// The starting chain with sharpening, and then a number of exposure edits.
    fn chain(stops: f32, more: usize) -> Result<EditChain, crate::EditError> {
        let mut chain = EditChain::starting(0.72);
        chain.edits[0] = exposure(stops)?;
        let sharpening = EditKind::Sharpening(Sharpening::default());
        chain.edits.push(Edit::new(sharpening));
        for _ in 0..more {
            chain.edits.push(exposure(0.1)?);
        }
        Ok(chain)
    }

    fn quick<'a>(stage: &'a SensorStage, chain: &'a EditChain, selected: Step) -> Quick<'a> {
        Quick {
            sensor_stage: stage,
            chain,
            selected,
            size: SIZE,
            is_half: false,
        }
    }

    /// What is kept, as its size and place along the chain, in order.
    fn kept(images: &KeptImages) -> Vec<((usize, usize), usize)> {
        let images = images.images.iter();
        let mut kept: Vec<_> = images.map(|image| (image.size, image.place().0)).collect();
        kept.sort();
        kept
    }

    #[test]
    fn test_kept_stage_finishes_as_an_export_does() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        for turn in [Turn::None, Turn::Clockwise] {
            let sensor = sensor(turn)?;
            let stage = KeptStage::develop(&sensor, &settings()?, &workers)?;
            let developed = develop(&sensor, &settings()?, &workers)?;
            assert_eq!(stage.image, developed.image);
            let edited = chain(0.5, 0)?.apply(developed.image, &workers)?;
            let finished = stage.finish(&chain(0.5, 0)?, &workers)?;
            assert_eq!(finished, fit_to_srgb(edited, &workers)?);
            assert_eq!(stage.bytes(), 2 * 90 * 60 * 12);
        }
        Ok(())
    }

    #[test]
    fn test_finish_with_steps_shows_the_image_after_each_step() -> Result<(), Box<dyn Error>> {
        let (stage, workers) = (kept_stage()?, Workers::all());
        let whole = chain(0.5, 2)?;
        let (image, pictures) = stage.finish_with_steps(&whole, SIZE, &workers)?;
        assert_eq!(image, stage.finish(&whole, &workers)?);
        assert_eq!(pictures.edits.len(), whole.edits.len());
        // Each is the last one of the chain that ends there.
        for length in 0..=whole.edits.len() {
            let start = EditChain {
                edits: whole.edits[..length].to_vec(),
            };
            let (end, start) = stage.finish_with_steps(&start, SIZE, &workers)?;
            assert_eq!(start.sensor_stage, pictures.sensor_stage);
            assert_eq!(start.edits, pictures.edits[..length]);
            let last = start.edits.last().unwrap_or(&start.sensor_stage);
            assert_eq!((last.width(), last.height()), SIZE);
            let end: Image<LinearSrgb> = average_as(&end, |pixel| pixel, SIZE, &workers)?;
            let pairs = last.pixels().iter().zip(end.pixels());
            let error: f32 = pairs.map(|(one, other)| (one[1] - other[1]).abs()).sum();
            assert!(
                error / (SIZE.0 * SIZE.1) as f32 <= 0.02,
                "{length}: {error}"
            );
        }
        // The room is wider than the photo.
        let (_, wide) = stage.finish_with_steps(&whole, (300, 20), &workers)?;
        let wide = wide.sensor_stage;
        assert_eq!((wide.width(), wide.height()), (30, 20));
        Ok(())
    }

    #[test]
    fn test_finish_with_steps_leaves_out_skipped_edits() -> Result<(), Box<dyn Error>> {
        let (stage, workers) = (kept_stage()?, Workers::all());
        for skipped in 0..3 {
            let mut with = chain(0.5, 0)?;
            let mut without = with.clone();
            with.edits[skipped].enabled = false;
            without.edits.remove(skipped);
            assert_eq!(
                stage.finish_with_steps(&with, SIZE, &workers)?,
                stage.finish_with_steps(&without, SIZE, &workers)?
            );
        }
        Ok(())
    }

    #[test]
    fn test_render_is_close_to_the_exact_preview() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let warmer = ChosenLight::new(7000.0, 10.0).map(WhiteBalanceSetting::Light)?;
        for turn in [Turn::None, Turn::Counterclockwise] {
            let sensor = sensor(turn)?;
            let stage = KeptStage::develop(&sensor, &settings()?, &workers)?;
            for white_balance in [WhiteBalanceSetting::AsShot, warmer] {
                let settings = SensorStage {
                    white_balance,
                    ..settings()?
                };
                let chain = chain(-0.5, 0)?;
                assert!(stage.suits(&settings));
                let quick = quick(&settings, &chain, Step::SensorStage);
                let found = KeptImages::default().render(&stage, &quick, ONE, &workers)?;
                assert_eq!((found.width(), found.height()), SIZE);
                let exact = KeptStage::develop(&sensor, &settings, &workers)?;
                let exact = exact.finish(&chain, &workers)?;
                let exact = reduce(&exact, SIZE.0, SIZE.1, &workers)?;
                let pairs = found.pixels().iter().zip(exact.pixels());
                let error: f32 = pairs.map(|(one, other)| (one[1] - other[1]).abs()).sum();
                let error = error / found.pixels().len() as f32;
                assert!(error < 0.02, "{turn:?}, {white_balance:?}: {error}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_suits_only_other_white_balances() -> Result<(), Box<dyn Error>> {
        let stage = kept_stage()?;
        assert!(stage.suits(&settings()?));
        assert!(!stage.suits(&SensorStage::default()));
        Ok(())
    }

    #[test]
    fn test_render_keeps_only_what_the_selected_step_leaves_alone() -> Result<(), Box<dyn Error>> {
        let (stage, settings) = (kept_stage()?, settings()?);
        let mut images = KeptImages::default();
        let mut render = |chain: &EditChain, settings: &SensorStage, selected, is_half| {
            let quick = Quick {
                is_half,
                ..quick(settings, chain, selected)
            };
            let image = images.render(&stage, &quick, usize::MAX, &Workers::all());
            image.map(|_| kept(&images))
        };
        // The exposure moves: only the image before it is kept.
        for stops in [0.5, 0.6] {
            let found = render(&chain(stops, 0)?, &settings, Step::Edit(0), false)?;
            assert_eq!(found, [(SIZE, 1)]);
        }
        // Sharpening: also those on the way to it.
        let found = render(&chain(0.6, 0)?, &settings, Step::Edit(2), false)?;
        assert_eq!(found, [(SIZE, 1), (SIZE, 2), (SIZE, 3)]);
        // An earlier edit makes the later ones useless. Both sizes stay.
        let found = render(&chain(0.7, 0)?, &settings, Step::Edit(0), true)?;
        assert_eq!(found, [((15, 10), 1), (SIZE, 1)]);
        // White balance starts from the camera colors.
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings
        };
        for stops in [0.7, 0.8] {
            let found = render(&chain(stops, 0)?, &warmer, Step::SensorStage, false)?;
            assert_eq!(found, [(SIZE, 0)]);
        }
        Ok(())
    }

    #[test]
    fn test_render_gives_the_same_whatever_is_kept() -> Result<(), Box<dyn Error>> {
        let stage = kept_stage()?;
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings()?
        };
        let mut skipped = chain(0.5, 12)?;
        skipped.edits[1].enabled = false;
        let chains = [chain(0.5, 12)?, chain(0.7, 12)?, skipped];
        for room in [0, ONE - 1, 3 * ONE, usize::MAX] {
            let mut images = KeptImages::default();
            for selected in [9, 0, 2, 14, 99]
                .map(Step::Edit)
                .into_iter()
                .chain([Step::SensorStage])
            {
                for settings in [settings()?, warmer] {
                    for chain in &chains {
                        for is_half in [false, true] {
                            let quick = Quick {
                                is_half,
                                ..quick(&settings, chain, selected)
                            };
                            let workers = Workers::all();
                            let found = images.render(&stage, &quick, room, &workers)?;
                            assert!(images.bytes() <= room);
                            let alone =
                                KeptImages::default().render(&stage, &quick, 0, &workers)?;
                            assert!(found == alone, "{room}, {quick:?}");
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_limit_to_drops_the_images_furthest_from_the_selected_step() -> Result<(), Box<dyn Error>>
    {
        let (stage, settings) = (kept_stage()?, settings()?);
        let chain = chain(0.5, 12)?;
        let mut images = KeptImages::default();
        let last = quick(&settings, &chain, Step::Edit(10));
        images.render(&stage, &last, 4 * ONE, &Workers::all())?;
        assert_eq!(kept(&images), [8, 9, 10, 11].map(|place| (SIZE, place)));
        // From the other end, they are the other way round.
        images.selected = Place::after(7);
        images.limit_to(2 * ONE + 1);
        assert_eq!(kept(&images), [8, 9].map(|place| (SIZE, place)));
        assert_eq!(images.bytes(), 2 * ONE);
        images.limit_to(0);
        assert_eq!(images.bytes(), 0);
        Ok(())
    }

    #[test]
    fn test_render_starts_again_from_another_stage() -> Result<(), Box<dyn Error>> {
        let (stage, settings) = (kept_stage()?, settings()?);
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings
        };
        let chain = chain(0.5, 0)?;
        let quick = quick(&warmer, &chain, Step::Edit(0));
        let mut images = KeptImages::default();
        let workers = Workers::all();
        let tinted = images.render(&stage, &quick, usize::MAX, &workers)?;
        let stage = KeptStage::develop(&sensor(Turn::None)?, &warmer, &workers)?;
        let found = images.render(&stage, &quick, usize::MAX, &workers)?;
        assert_ne!(found, tinted);
        let alone = KeptImages::default().render(&stage, &quick, 0, &workers)?;
        assert_eq!(found, alone);
        Ok(())
    }

    #[test]
    fn test_abandoned_render_gives_no_image() -> Result<(), Box<dyn Error>> {
        let (stage, settings) = (kept_stage()?, settings()?);
        let switch = AbandonSwitch::default();
        switch.abandon();
        let workers = Workers::all().abandoned_by(&switch);
        let chain = chain(0.5, 0)?;
        let quick = quick(&settings, &chain, Step::Edit(0));
        let result = KeptImages::default().render(&stage, &quick, ONE, &workers);
        assert_eq!(result, Err(Abandoned));
        Ok(())
    }
}
