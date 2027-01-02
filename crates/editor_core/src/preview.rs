//! The images that are kept for an open photo, and the quick previews that are made from them.
//!
//! An exact preview is the finished image, as [`KeptStage::finish`] gives it, and then reduced. A quick one starts
//! from an image that is already reduced, so it is only close to that. It has a type of its own, [`QuickImage`], and
//! so can never be exported.
//!
//! A quick preview can be of a part of the photo. Then only that part is calculated, with what the edits need around
//! it, and its pixels are exactly those that the whole would have there.
//!
//! Previews show the picture: what lies in the photo's frame. Edits still get what lies beyond it.

use std::sync::Arc;

use crate::color::{fit_to_srgb, srgb_from_oklab, to_oklab};
use crate::develop::{SensorStage, Warning, camera_colors, finish, framed, retint};
use crate::edit::{EditChain, EditKind};
use crate::error::{Abandoned, PickError};
use crate::frame::{Framed, Framing};
use crate::histogram::Histogram;
use crate::image::{Image, LinearCamera, LinearSrgb, Oklab};
use crate::neutral;
use crate::part::Part;
use crate::reduce::{Grid, average_as, fitted_size, reduce_as};
use crate::sensor::{Calibration, SensorValues};
use crate::state::Step;
use crate::white_balance::ChosenLight;
use crate::workers::Workers;

/// What the sensor stage gives at full size, kept so that a change to an edit does not need that stage again.
#[derive(Debug)]
pub struct KeptStage {
    settings: SensorStage,
    calibration: Calibration,
    /// The demosaiced camera colors. No value is limited, and the image is not turned upright.
    camera: Image<LinearCamera>,
    /// The upright image, for edits to work on. Its frame is the whole photo.
    image: Framed,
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
        let image = finish(copy, &calibration, settings.white_balance, workers)?;
        Ok(Self {
            settings: *settings,
            calibration,
            image: framed(image, &calibration),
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
        self.camera.bytes() + self.image.image.bytes()
    }

    /// What the photo's frames depend on.
    pub fn framing(&self) -> &Framing {
        &self.image.framing
    }

    /// A copy of the image that edits work on.
    fn copied(&self, workers: &Workers) -> Result<Framed, Abandoned> {
        Ok(Framed {
            image: self.image.image.copied(workers)?,
            ..self.image
        })
    }

    /// Whether a quick preview with these settings can be made from it: they differ in white balance at most.
    pub fn suits(&self, settings: &SensorStage) -> bool {
        let same_light = SensorStage {
            white_balance: self.settings.white_balance,
            ..*settings
        };
        same_light == self.settings
    }

    /// The light that makes the photo neutral around this column and row of the whole photo: on average over a square of
    /// 25 x 25 pixels, as far as the photo has them, and without those that are blown out.
    ///
    /// It looks at the camera colors without any white balance, so the one that is set makes no real difference. No
    /// edit does either.
    ///
    /// # Errors
    ///
    /// When most of the square is blown out, it is too dark, or no light that can be chosen makes it neutral.
    pub fn neutral_light(&self, (column, row): (usize, usize)) -> Result<ChosenLight, PickError> {
        let size = self.framing().size();
        let picked = Part {
            left: column.min(size.0 - 1),
            top: row.min(size.1 - 1),
            width: 1,
            height: 1,
        };
        let square = picked.widened(neutral::REACH, size);
        let (_, square) = square.before_turn(self.calibration.turn, size);
        let amplified = (self.settings.white_balance).amplification(&self.calibration);
        let rows = self.camera.pixels().chunks_exact(self.camera.width());
        let rows = rows.skip(square.top).take(square.height);
        let pixels = rows.flat_map(|row| &row[square.left..square.right()]);
        let recorded = pixels.map(|pixel| std::array::from_fn(|at| pixel[at] / amplified[at]));
        neutral::neutral_light(recorded, &self.calibration.colors)
    }

    /// The finished picture with these edits, at full size, cut to its frame, and in the colors that an export has.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn finish(
        &self,
        chain: &EditChain,
        workers: &Workers,
    ) -> Result<Image<LinearSrgb>, Abandoned> {
        let edited = chain.apply(self.copied(workers)?, workers)?;
        fit_to_srgb(edited.cut(workers)?, workers)
    }

    /// The same finished image, together with a small picture of the image after each step, and a histogram of the
    /// image that reaches each tone curve. Each picture is made by averaging the full-size image inside the frame that it
    /// has after that step, and is as large as fits in `room`, a width and a height. A histogram counts every pixel,
    /// those outside the frame too.
    ///
    /// With a step in `after`, this also gives what [`finish`](Self::finish) would with the chain cut off after that
    /// step, but cut to the frame of the finished image.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn finish_with_steps(
        &self,
        chain: &EditChain,
        after: Option<Step>,
        room: (usize, usize),
        workers: &Workers,
    ) -> Result<FinishedSteps, Abandoned> {
        let picture = |framed: &Framed| -> Result<Image<LinearSrgb>, Abandoned> {
            let frame = framed.frame;
            let size = fitted_size(frame.size(), room);
            let small: Image<LinearSrgb> =
                average_as(&framed.image, srgb_from_oklab, &frame, size, workers)?;
            fit_to_srgb(to_oklab(small, workers)?, workers)
        };
        let sensor_stage = picture(&self.image)?;
        let mut framed = self.copied(workers)?;
        let mut edits = Vec::new();
        let mut histograms: Vec<(usize, Histogram)> = Vec::new();
        let frame = chain.frame(self.framing());
        let finished = |framed: &Framed| fit_to_srgb(framed.image.part(&frame, workers)?, workers);
        let mut after_step = match after {
            Some(Step::SensorStage) => Some(finished(&framed)?),
            _ => None,
        };
        for (at, edit) in chain.edits.iter().enumerate() {
            // A curve that is skipped can still be edited, so it has one too. Several in a row can share one.
            let is_counted = histograms.last().is_some_and(|(at, _)| *at == edits.len());
            if matches!(edit.kind, EditKind::ToneCurve(_)) && !is_counted {
                histograms.push((edits.len(), Histogram::of(&framed.image, workers)?));
            }
            if edit.enabled {
                framed = edit.kind.apply_framed(framed, workers)?;
                edits.push(picture(&framed)?);
            }
            if after == Some(Step::Edit(at)) {
                after_step = Some(finished(&framed)?);
            }
        }
        let pictures = StepPictures {
            sensor_stage,
            edits,
            histograms,
        };
        Ok(FinishedSteps {
            image: fit_to_srgb(framed.cut(workers)?, workers)?,
            after_step,
            pictures,
        })
    }

    /// The camera colors, which are not upright, reduced so that they have this grid once they are, and of them those
    /// that then make up this part of it.
    fn reduced_camera(
        &self,
        grid: &Grid,
        part: &Part,
        workers: &Workers,
    ) -> Result<Image<LinearCamera>, Abandoned> {
        let (grid, part) = grid.before_turn(self.calibration.turn, part);
        if grid.is_full_size() {
            return self.camera.part(&part, workers);
        }
        reduce_as(&self.camera, |pixel| pixel, &grid, &part, workers)
    }

    /// This part of the image that edits work on, reduced to this grid.
    fn reduced_image(
        &self,
        grid: &Grid,
        part: &Part,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        let image = &self.image.image;
        if grid.is_full_size() {
            // The very pixels that the exact preview starts from.
            return image.part(part, workers);
        }
        let linear: Image<LinearSrgb> = reduce_as(image, srgb_from_oklab, grid, part, workers)?;
        to_oklab(linear, workers)
    }
}

/// What [`KeptStage::finish_with_steps`] gives.
#[derive(Debug, Clone, PartialEq)]
pub struct FinishedSteps {
    /// The finished picture, cut to its frame.
    pub image: Image<LinearSrgb>,
    /// The image after the step that was asked for, at full size, cut to the same frame and in the same colors.
    pub after_step: Option<Image<LinearSrgb>>,
    /// The pictures and histograms.
    pub pictures: StepPictures,
}

/// Small pictures of the image after each step, in the colors of linear sRGB from 0 to 1, and the histograms of tone
/// curves.
#[derive(Debug, Clone, PartialEq)]
pub struct StepPictures {
    /// The image after the sensor stage.
    pub sensor_stage: Image<LinearSrgb>,
    /// The image after each edit that is not skipped.
    pub edits: Vec<Image<LinearSrgb>>,
    /// The lightness of the image that reaches each tone curve, skipped ones included, after this many edits that are
    /// not skipped.
    pub histograms: Vec<(usize, Histogram)>,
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
pub struct QuickImage {
    image: Image<LinearSrgb>,
    photo: (usize, usize),
    part: Part,
}

impl QuickImage {
    /// The width and height that the whole picture has in pixels of this size. It is what lies in the photo's frame.
    pub fn photo(&self) -> (usize, usize) {
        self.photo
    }

    /// Which part of the picture it shows.
    pub fn part(&self) -> Part {
        self.part
    }

    /// The pixels of that part, row by row from the top left.
    pub fn pixels(&self) -> &[[f32; 3]] {
        self.image.pixels()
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
    /// The width and height that the finished picture is shown with, both from 1 to those of its frame.
    pub size: (usize, usize),
    /// The part of it that is visible, which lies within that size.
    pub part: Part,
    /// Whether to calculate only half the width and height.
    pub is_half: bool,
}

impl Quick<'_> {
    /// What to calculate to show the picture with this width and height.
    fn plan(&self, framing: &Framing, size: (usize, usize)) -> Plan {
        let grid = Grid::new(framing.size(), self.chain.frame(framing), size);
        let (reduction, framed) = (grid.reduction(), grid.framed());
        let edits: Vec<&EditKind> = self.edits().collect();
        let visible = self.part.resized(self.size, grid.size());
        let mut parts = vec![visible.moved((framed.left, framed.top))];
        for edit in edits.iter().rev() {
            let after = parts[parts.len() - 1];
            // Beyond the frame there are more of the photo's pixels, and an edit needs those too.
            parts.push(after.widened(edit.margin(reduction), grid.whole()));
        }
        parts.reverse();
        Plan {
            grid,
            reduction,
            parts,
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

    /// How many edits that are not skipped there are up to the selected step, with that one.
    fn edits_to_selected(&self) -> usize {
        match self.selected {
            Step::SensorStage => 0,
            Step::Edit(at) => {
                let edits = self.chain.edits.get(..=at).unwrap_or(&self.chain.edits);
                enabled(edits).count()
            }
        }
    }
}

/// What a quick preview calculates.
#[derive(Debug)]
struct Plan {
    /// The reduced pixels of the whole photo.
    grid: Grid,
    /// How many of the full-size image's pixels one pixel is wide and high.
    reduction: f32,
    /// The part of the grid that is needed before the first edit, and after each. It becomes smaller with each that
    /// looks beyond a pixel's own place.
    parts: Vec<Part>,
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
    /// How much memory the images may take, in bytes.
    room: usize,
}

/// A reduced image, with all that it depends on.
#[derive(Debug, Clone)]
struct KeptImage {
    /// The settings of the [`KeptStage`] that it was made from.
    from: SensorStage,
    grid: Grid,
    /// Which part of that grid it is.
    part: Part,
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

    /// Whether this quick preview could start from it, with one of these plans.
    fn is_useful(&self, quick: &Quick<'_>, plans: &[Plan], stage: &KeptStage) -> bool {
        let plan = plans.iter().find(|plan| plan.grid == self.grid);
        let Some(plan) = plan.filter(|_| self.from == stage.settings) else {
            return false;
        };
        let (is_same, edits) = match &self.content {
            Content::Camera(_) => (true, 0),
            Content::Edited(settings, edits, _) => {
                let mut next = quick.edits();
                let is_same = settings == quick.sensor_stage
                    && edits.iter().all(|edit| next.next() == Some(edit));
                (is_same, edits.len())
            }
        };
        let needed = plan.parts.get(edits);
        is_same && needed.is_some_and(|needed| self.part.holds(needed))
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
        let (image, _) = self.render_sides(stage, quick, None, room, workers)?;
        Ok(image)
    }

    /// The same, and with `sides` also a quick preview of the image after the selected step: the one that the chain would
    /// give if it were cut off there. Both are made in one go, in the same size.
    ///
    /// `sides` are the parts to show, first of the image after the selected step and then of the finished one. Both must
    /// lie in the part that `quick` asks for. Bringing colors into sRGB can take most of the time, so what is not seen
    /// of a side is left out.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn render_sides(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        sides: Option<[Part; 2]>,
        room: usize,
        workers: &Workers,
    ) -> Result<(QuickImage, Option<QuickImage>), Abandoned> {
        let to_selected = sides.map(|_| quick.edits_to_selected());
        self.selected = quick.place();
        self.room = room;
        let plans = [quick.size, half(quick.size)].map(|size| quick.plan(stage.framing(), size));
        self.images
            .retain(|image| image.is_useful(quick, &plans, stage));
        let plan = &plans[usize::from(quick.is_half)];
        let visible = plan.parts[plan.parts.len() - 1];
        let framed = plan.grid.framed();
        let [left, right] = sides.map_or([visible; 2], |sides| {
            sides.map(|part| {
                let part = part.resized(quick.size, framed.size());
                part.moved((framed.left, framed.top))
            })
        });
        let shown = |image, part: Part| -> Result<QuickImage, Abandoned> {
            Ok(QuickImage {
                image: fit_to_srgb(image, workers)?,
                photo: framed.size(),
                part: part.within(&framed),
            })
        };
        // The image after so many edits, if that is the selected step. It is a copy of its own, which no edit gets.
        let selected = |image: &Image<Oklab>, edits: usize| -> Result<_, Abandoned> {
            if to_selected != Some(edits) {
                return Ok(None);
            }
            let image = image.part(&left.within(&plan.parts[edits]), workers)?;
            shown(image, left).map(Some)
        };
        let most = to_selected.unwrap_or(usize::MAX);
        let (mut image, done) = match self.longest(&plan.grid, most) {
            Some((image, part, done)) => {
                (image.part(&plan.parts[done].within(&part), workers)?, done)
            }
            None => {
                let image = self.sensor_stage(stage, quick, plan, workers)?;
                self.keep_edited(stage, quick, plan, 0, &image, workers)?;
                (image, 0)
            }
        };
        // Patent condition (ADR-0090): each edit gets one image, which is either reduced or not. At 50%, and
        // where the photo is made smaller to fit, that is a reduced one, and all that the edits learn of the full-size
        // image is `reduction`. At 100% and above it is a part of the full-size image itself, `reduction` is 1, and no
        // reduced image is used.
        let mut after_selected = selected(&image, done)?;
        for (number, edit) in quick.edits().enumerate().skip(done) {
            image = edit.apply(image, plan.reduction, workers)?;
            let (before, after) = (&plan.parts[number], &plan.parts[number + 1]);
            if before != after {
                image = image.part(&after.within(before), workers)?;
            }
            self.keep_edited(stage, quick, plan, number + 1, &image, workers)?;
            if after_selected.is_none() {
                after_selected = selected(&image, number + 1)?;
            }
        }
        if right != visible {
            image = image.part(&right.within(&visible), workers)?;
        }
        Ok((shown(image, right)?, after_selected))
    }

    /// The image on this grid after the most edits, but at most this many, which part of the grid it is, and how many edits
    /// those are. Only images that are useful may be left.
    fn longest(&self, grid: &Grid, most: usize) -> Option<(&Image<Oklab>, Part, usize)> {
        let images = self.images.iter().filter(|image| image.grid == *grid);
        let edited = images.filter_map(|kept| match &kept.content {
            Content::Edited(_, edits, image) => Some((&**image, kept.part, edits.len())),
            Content::Camera(_) => None,
        });
        let edited = edited.filter(|(_, _, edits)| *edits <= most);
        edited.max_by_key(|(_, _, edits)| *edits)
    }

    /// The part of the reduced image after the sensor stage that the edits need.
    fn sensor_stage(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        plan: &Plan,
        workers: &Workers,
    ) -> Result<Image<Oklab>, Abandoned> {
        let (grid, needed) = (&plan.grid, plan.parts[0]);
        if stage.settings == *quick.sensor_stage {
            return stage.reduced_image(grid, &needed, workers);
        }
        let camera = self.images.iter().find_map(|image| match &image.content {
            Content::Camera(camera) if image.grid == *grid => {
                Some((Arc::clone(camera), image.part))
            }
            _ => None,
        });
        let (camera, part) = match camera {
            Some(camera) => camera,
            None => {
                let camera = Arc::new(stage.reduced_camera(grid, &needed, workers)?);
                let content = Content::Camera(Arc::clone(&camera));
                self.keep(stage, grid, needed, content);
                (camera, needed)
            }
        };
        let to = quick.sensor_stage.white_balance;
        let from = stage.settings.white_balance;
        // It is kept as the camera recorded it, not upright.
        let turn = stage.calibration.turn;
        let (_, needed) = needed.within(&part).before_turn(turn, part.size());
        let camera = camera.part(&needed, workers)?;
        let camera = retint(camera, &stage.calibration, from, to, workers)?;
        finish(camera, &stage.calibration, to, workers)
    }

    /// Keeps the image after this many edits, if adjusting the selected step leaves it as it is.
    fn keep_edited(
        &mut self,
        stage: &KeptStage,
        quick: &Quick<'_>,
        plan: &Plan,
        edits: usize,
        image: &Image<Oklab>,
        workers: &Workers,
    ) -> Result<(), Abandoned> {
        if Place::after(edits).0 > self.selected.0 {
            return Ok(());
        }
        let done = quick.edits().take(edits).cloned().collect();
        let image = Arc::new(image.copied(workers)?);
        let content = Content::Edited(*quick.sensor_stage, done, image);
        self.keep(stage, &plan.grid, plan.parts[edits], content);
        Ok(())
    }

    /// Keeps an image, unless it is the first to drop.
    fn keep(&mut self, stage: &KeptStage, grid: &Grid, part: Part, content: Content) {
        self.images.push(KeptImage {
            from: stage.settings,
            grid: *grid,
            part,
            content,
        });
        self.limit_to(self.room);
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
    use crate::compose::Compose;
    use crate::develop::{WhiteBalanceSetting, develop};
    use crate::edit::Edit;
    use crate::exposure::Exposure;
    use crate::hot_pixels::HotPixelFix;
    use crate::reduce::reduce;
    use crate::sensor::tests::{calibration, x_trans};
    use crate::sensor::{AspectRatio, Crop, Turn};
    use crate::sharpening::{Sharpening, SharpeningSettings};
    use crate::tone_curve::ToneCurve;
    use crate::workers::AbandonSwitch;

    const SIZE: (usize, usize) = (30, 20);

    /// The memory that one image of [`SIZE`] takes.
    const ONE: usize = 30 * 20 * 12;

    /// A photo of 90 x 60 pixels with smooth colors and a few edges.
    fn sensor(turn: Turn) -> Result<SensorValues, crate::SensorError> {
        sensor_of((90, 60), turn)
    }

    /// The same for another width and height, which the photo has once it is upright.
    fn sensor_of(size: (usize, usize), turn: Turn) -> Result<SensorValues, crate::SensorError> {
        let (width, height) = match turn {
            Turn::None | Turn::Half => size,
            Turn::Clockwise | Turn::Counterclockwise => (size.1, size.0),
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
            (1300 + (20 * row + 10 * column) % 2200 + bright) as u16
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
            part: Part::whole(SIZE),
            is_half: false,
        }
    }

    /// What is kept, as its size and place along the chain, in order.
    fn kept(images: &KeptImages) -> Vec<((usize, usize), usize)> {
        let images = images.images.iter();
        let mut kept: Vec<_> = images
            .map(|image| (image.grid.size(), image.place().0))
            .collect();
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
            let edited = chain(0.5, 0)?
                .apply(developed.image, &workers)?
                .cut(&workers)?;
            let finished = stage.finish(&chain(0.5, 0)?, &workers)?;
            assert_eq!(finished, fit_to_srgb(edited, &workers)?);
            assert_eq!(stage.bytes(), 2 * 90 * 60 * 12);
        }
        Ok(())
    }

    /// Where the photo of [`with_gray`] is gray, as columns and rows.
    const GRAY: [std::ops::Range<usize>; 2] = [50..90, 0..40];

    /// A photo of 90 x 60 pixels in strong colors, but for a gray square in its top right corner. The left part of the
    /// gray is blown out up to this column.
    fn with_gray(turn: Turn, blown: usize) -> Result<SensorValues, crate::SensorError> {
        let plain = sensor(turn)?;
        let (width, height) = (plain.width(), plain.crop().height);
        let calibration = *plain.calibration();
        let values = (0..width * height).map(|at| {
            let (row, column) = (at / width, at % width);
            let color = calibration.layout.color(row, column) as usize;
            // Where that is once the photo is upright.
            let (x, y) = match turn {
                Turn::None => (column, row),
                Turn::Half => (width - 1 - column, height - 1 - row),
                Turn::Clockwise => (height - 1 - row, column),
                Turn::Counterclockwise => (row, width - 1 - column),
            };
            if !GRAY[0].contains(&x) || !GRAY[1].contains(&y) {
                [5000, 1500, 1800][color]
            } else if x < blown {
                9000
            } else {
                // Gray in a warmer light than daylight, which is not the one that the camera found.
                [4000, 3400, 2650][color]
            }
        });
        SensorValues::new(values.collect(), width, plain.crop(), calibration)
    }

    #[test]
    fn test_neutral_light_makes_the_picked_place_neutral_however_the_photo_is_turned()
    -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        for turn in [
            Turn::None,
            Turn::Half,
            Turn::Clockwise,
            Turn::Counterclockwise,
        ] {
            let sensor = with_gray(turn, 0)?;
            let as_shot = KeptStage::develop(&sensor, &settings()?, &workers)?;
            // The middle, the photo's corner, and as far out as a whole square of 25 pixels still fits in the gray.
            for at in [(70, 20), (89, 0), (64, 25)] {
                let light = as_shot.neutral_light(at)?;
                let picked = SensorStage {
                    white_balance: WhiteBalanceSetting::Light(light),
                    ..settings()?
                };
                let stage = KeptStage::develop(&sensor, &picked, &workers)?;
                // In Oklab, a gray has no chroma.
                let [_, a, b] = stage.image.image.pixels()[20 * 90 + 70];
                assert!(a.hypot(b) < 2e-3, "{turn:?}, {at:?}, {light:?}: {a}, {b}");
                // Another white balance does not change what the same place gives.
                let again = stage.neutral_light(at)?.light();
                assert!((again.temperature - light.light().temperature).abs() <= 2.0);
                assert!((again.tint - light.light().tint).abs() <= 0.11);
            }
            // Three columns or rows of the strong color beside it change the average.
            let middle = as_shot.neutral_light((70, 20))?.light();
            for at in [(59, 20), (70, 30)] {
                let found = as_shot.neutral_light(at).map(ChosenLight::light);
                let is_other =
                    found.is_ok_and(|light| (light.temperature - middle.temperature).abs() > 50.0);
                assert!(is_other, "{turn:?}, {at:?}: {found:?}, {middle:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_neutral_light_leaves_out_what_is_blown() -> Result<(), Box<dyn Error>> {
        let pick = |blown, at| -> Result<_, Box<dyn Error>> {
            let sensor = with_gray(Turn::None, blown)?;
            let stage = KeptStage::develop(&sensor, &settings()?, &Workers::all())?;
            Ok(stage.neutral_light(at))
        };
        let light = pick(0, (76, 13))??.light();
        // Some columns of the square are blown. Right beside them, demosaicing mixes in a little of it.
        let beside = pick(68, (76, 13))??.light();
        assert!((beside.temperature / light.temperature - 1.0).abs() < 0.03);
        assert_eq!(pick(80, (76, 13))?, Err(PickError::BlownOut));
        Ok(())
    }

    #[test]
    fn test_finish_with_steps_shows_the_image_after_each_step() -> Result<(), Box<dyn Error>> {
        let (stage, workers) = (kept_stage()?, Workers::all());
        let whole = chain(0.5, 2)?;
        let all = stage.finish_with_steps(&whole, None, SIZE, &workers)?;
        let (image, pictures) = (all.image, all.pictures);
        assert!(all.after_step.is_none());
        assert_eq!(image, stage.finish(&whole, &workers)?);
        assert_eq!(pictures.edits.len(), whole.edits.len());
        // Each is the last one of the chain that ends there.
        for length in 0..=whole.edits.len() {
            let start = EditChain {
                edits: whole.edits[..length].to_vec(),
            };
            let start = stage.finish_with_steps(&start, None, SIZE, &workers)?;
            let (end, start) = (start.image, start.pictures);
            assert_eq!(start.sensor_stage, pictures.sensor_stage);
            assert_eq!(start.edits, pictures.edits[..length]);
            let last = start.edits.last().unwrap_or(&start.sensor_stage);
            assert_eq!((last.width(), last.height()), SIZE);
            let end: Image<LinearSrgb> =
                average_as(&end, |pixel| pixel, &Part::whole((90, 60)), SIZE, &workers)?;
            let pairs = last.pixels().iter().zip(end.pixels());
            let error: f32 = pairs.map(|(one, other)| (one[1] - other[1]).abs()).sum();
            assert!(
                error / (SIZE.0 * SIZE.1) as f32 <= 0.02,
                "{length}: {error}"
            );
        }
        // The room is wider than the photo.
        let wide = stage.finish_with_steps(&whole, None, (300, 20), &workers)?;
        let wide = wide.pictures.sensor_stage;
        assert_eq!((wide.width(), wide.height()), (30, 20));
        Ok(())
    }

    #[test]
    fn test_finish_with_steps_shows_each_step_in_the_frame_it_has() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let sensor = sensor_of((90, 80), Turn::Clockwise)?;
        let calibration = Calibration {
            aspect_ratio: AspectRatio {
                width: 1,
                height: 1,
            },
            ..*sensor.calibration()
        };
        let sensor = SensorValues::new(
            sensor.values().to_vec(),
            sensor.width(),
            sensor.crop(),
            calibration,
        )?;
        let stage = KeptStage::develop(&sensor, &settings()?, &workers)?;
        let mut chain = chain(0.5, 0)?;
        let plain = stage.finish_with_steps(&chain, None, (30, 30), &workers)?;
        let compose = EditKind::Compose(Compose::default());
        chain.edits.insert(1, Edit::new(compose));
        let made = stage.finish_with_steps(&chain, None, (30, 30), &workers)?;
        let size = |image: &Image<LinearSrgb>| (image.width(), image.height());
        let sizes: Vec<_> = made.pictures.edits.iter().map(size).collect();
        assert_eq!(size(&made.pictures.sensor_stage), (30, 27));
        assert_eq!(sizes, [(30, 27), (30, 30), (30, 30), (30, 30)]);
        // The frame is in the middle of what it leaves of the whole image.
        let frame = Part {
            left: 5,
            top: 0,
            width: 80,
            height: 80,
        };
        assert!(made.image == plain.image.part(&frame, &workers)?);
        // The histogram is of every pixel, and so it stays the same.
        assert_eq!(made.pictures.histograms[0].0, 2);
        assert_eq!(
            made.pictures.histograms[0].1,
            plain.pictures.histograms[0].1
        );
        Ok(())
    }

    /// Every step of this chain, each with the chain that ends after it, in the frame of the whole chain.
    fn cut_off(chain: &EditChain) -> Vec<(Step, EditChain)> {
        let lengths = 0..=chain.edits.len();
        let cut = lengths.map(|length| {
            let step = length.checked_sub(1).map_or(Step::SensorStage, Step::Edit);
            (step, chain.cut_off(step))
        });
        cut.collect()
    }

    #[test]
    fn test_finish_with_steps_gives_the_image_of_the_chain_cut_off_after_a_step()
    -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        // With 3:2, only a part of it is the picture.
        let sensor = sensor_of((90, 70), Turn::None)?;
        let stage = KeptStage::develop(&sensor, &settings()?, &workers)?;
        let mut chain = chain(0.5, 2)?;
        chain.edits[3].enabled = false;
        let compose = EditKind::Compose(Compose::default());
        chain.edits.insert(2, Edit::new(compose));
        let plain = stage.finish_with_steps(&chain, None, SIZE, &workers)?;
        for (step, cut) in cut_off(&chain) {
            let mut found = stage.finish_with_steps(&chain, Some(step), SIZE, &workers)?;
            let after_step = found.after_step.take();
            assert!(
                after_step == Some(stage.finish(&cut, &workers)?),
                "{step:?}"
            );
            // Nothing else is another because of it.
            assert!(found == plain);
        }
        Ok(())
    }

    #[test]
    fn test_render_sides_equals_the_chain_cut_off_whatever_was_kept() -> Result<(), Box<dyn Error>>
    {
        let (full, workers) = ((201, 150), Workers::all());
        let stage = KeptStage::develop(&sensor_of(full, Turn::None)?, &settings()?, &workers)?;
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings()?
        };
        let mut chain = chain(0.5, 2)?;
        chain.edits.push(chain.edits[2].clone());
        chain.edits[3].enabled = false;
        let mut framed = chain.clone();
        let compose = EditKind::Compose(Compose::default());
        framed.edits.insert(3, Edit::new(compose));
        // From the last step to the first, so that images that reach further than the selected step are kept too.
        let mut images = KeptImages::default();
        for chain in [chain, framed] {
            let full = chain.frame(stage.framing()).size();
            let halved = fitted_size(full, (100, 75));
            for settings in [settings()?, warmer] {
                for (size, is_half) in [(full, false), (halved, false), (halved, true)] {
                    let part = parts(size)[4];
                    for (step, cut) in cut_off(&chain).into_iter().rev() {
                        let sides = Quick {
                            size,
                            part,
                            is_half,
                            ..quick(&settings, &chain, step)
                        };
                        let room = usize::MAX;
                        // Each side only where it is seen, with a column that both have.
                        let middle = part.width / 2;
                        let left = Part {
                            width: middle + 1,
                            ..part
                        };
                        let right = Part {
                            left: part.left + middle,
                            width: part.width - middle,
                            ..part
                        };
                        let both = Some([left, right]);
                        let found = images.render_sides(&stage, &sides, both, room, &workers)?;
                        let alone = |chain, part| {
                            let quick = Quick {
                                chain,
                                part,
                                ..sides
                            };
                            KeptImages::default().render(&stage, &quick, 0, &workers)
                        };
                        let (whole, cut) = (alone(&chain, right)?, alone(&cut, left)?);
                        assert!(found == (whole, Some(cut)), "{step:?}, {size:?}, {is_half}");
                    }
                }
            }
        }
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
            let mut found = stage.finish_with_steps(&with, None, SIZE, &workers)?;
            let expected = stage.finish_with_steps(&without, None, SIZE, &workers)?;
            if skipped == 1 {
                // The curve itself, which still has a histogram.
                assert_eq!(found.pictures.histograms.len(), 1);
                found.pictures.histograms.clear();
            }
            assert_eq!(found, expected);
        }
        Ok(())
    }

    #[test]
    fn test_finish_with_steps_counts_the_image_that_reaches_each_curve()
    -> Result<(), Box<dyn Error>> {
        let (stage, workers) = (kept_stage()?, Workers::all());
        let curve = || Edit::new(EditKind::ToneCurve(ToneCurve::starting(0.72)));
        let skipped = || Edit {
            enabled: false,
            ..curve()
        };
        let edits = vec![
            curve(),
            exposure(-1.0)?,
            skipped(),
            curve(),
            exposure(2.0)?,
            skipped(),
        ];
        let chain = EditChain { edits };
        let steps = stage.finish_with_steps(&chain, None, SIZE, &workers)?;
        let pictures = steps.pictures;
        let places: Vec<usize> = pictures.histograms.iter().map(|(at, _)| *at).collect();
        assert_eq!(places, [0, 2, 4]);
        for ((_, found), before) in pictures.histograms.iter().zip([0, 2, 5]) {
            let before = EditChain {
                edits: chain.edits[..before].to_vec(),
            };
            let image = before.apply(stage.image.clone(), &workers)?;
            assert_eq!(*found, Histogram::of(image.image(), &workers)?);
        }
        assert_ne!(pictures.histograms[0].1, pictures.histograms[1].1);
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
                assert_eq!((found.photo(), found.part()), (SIZE, Part::whole(SIZE)));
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

    /// Parts of an image of this size in every corner, at every border and in the middle.
    fn parts((width, height): (usize, usize)) -> Vec<Part> {
        let (across, down) = (width / 9 + 1, height / 7 + 1);
        let tops = [0, (height - down) / 2, height - down];
        let parts = tops.into_iter().flat_map(|top| {
            [0, (width - across) / 2, width - across].map(|left| Part {
                left,
                top,
                width: across,
                height: down,
            })
        });
        parts.chain([Part::whole((width, height))]).collect()
    }

    /// An edit of every kind, and chains of several. On photos of 401 x 299 pixels from [`sensor_of`], which are cropped to
    /// 3:2, some have a smaller frame.
    fn chains() -> Result<Vec<EditChain>, Box<dyn Error>> {
        let strong = SharpeningSettings {
            amount: 8.0,
            detail_size: 3.0,
            noise_threshold: 0.0,
            detail_limit: 20.0,
        };
        let strong = EditKind::Sharpening(Sharpening::new(1, strong)?);
        let sharpening = EditKind::Sharpening(Sharpening::default());
        let exposure = EditKind::Exposure(Exposure::new(1, 0.7)?);
        let compose = EditKind::Compose(Compose::default());
        let curve = EditKind::ToneCurve(ToneCurve::starting(0.72));
        for kind in [&exposure, &curve, &strong, &compose] {
            // A new kind of edit must be added to the chains below.
            match kind {
                EditKind::Exposure(_)
                | EditKind::ToneCurve(_)
                | EditKind::Sharpening(_)
                | EditKind::Compose(_) => {}
            }
        }
        let chains = [
            vec![],
            vec![&exposure],
            vec![&curve],
            vec![&strong],
            vec![&strong, &strong, &strong],
            vec![&sharpening, &exposure, &strong, &curve],
            vec![&compose],
            vec![&strong, &compose, &sharpening, &curve],
        ];
        let chain = |kinds: Vec<&EditKind>| EditChain {
            edits: kinds.into_iter().cloned().map(Edit::new).collect(),
        };
        Ok(chains.map(chain).into())
    }

    #[test]
    fn test_part_at_full_size_equals_that_part_of_the_finished_image() -> Result<(), Box<dyn Error>>
    {
        let (full, workers) = ((401, 299), Workers::all());
        for turn in [Turn::None, Turn::Clockwise] {
            let stage = KeptStage::develop(&sensor_of(full, turn)?, &settings()?, &workers)?;
            for chain in chains()? {
                let finished = stage.finish(&chain, &workers)?;
                let size = (finished.width(), finished.height());
                assert_eq!(size != full, chain.has_compose());
                for part in parts(size) {
                    let settings = settings()?;
                    let quick = Quick {
                        size,
                        part,
                        ..quick(&settings, &chain, Step::Edit(0))
                    };
                    let found = KeptImages::default().render(&stage, &quick, 0, &workers)?;
                    assert_eq!((found.photo(), found.part()), (size, part));
                    let expected = finished.part(&part, &workers)?;
                    assert!(found.image == expected, "{turn:?}, {part:?}, {chain:?}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_part_equals_that_part_of_the_whole_quick_preview() -> Result<(), Box<dyn Error>> {
        let (full, workers) = ((401, 299), Workers::all());
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings()?
        };
        for turn in [
            Turn::None,
            Turn::Half,
            Turn::Clockwise,
            Turn::Counterclockwise,
        ] {
            let stage = KeptStage::develop(&sensor_of(full, turn)?, &settings()?, &workers)?;
            let chains = chains()?;
            for (settings, chain) in [
                (warmer, &chains[5]),
                (settings()?, &chains[4]),
                (warmer, &chains[7]),
                (settings()?, &chains[7]),
            ] {
                let frame = chain.frame(stage.framing());
                // At 100%, 50% and some size between that and half of it.
                for (room, is_half) in [(full, false), ((201, 150), false), ((171, 127), true)] {
                    let size = fitted_size(frame.size(), room);
                    let whole = Quick {
                        size,
                        part: Part::whole(size),
                        is_half,
                        ..quick(&settings, chain, Step::SensorStage)
                    };
                    let all = KeptImages::default().render(&stage, &whole, 0, &workers)?;
                    for part in parts(size) {
                        let quick = Quick { part, ..whole };
                        let found = KeptImages::default().render(&stage, &quick, 0, &workers)?;
                        assert_eq!(found.photo(), all.photo());
                        // Half the size still shows all of the part.
                        let back = found.part().resized(found.photo(), size);
                        assert!(back.holds(&part));
                        let expected = all.image.part(&found.part(), &workers)?;
                        assert!(found.image == expected, "{turn:?}, {size:?}, {part:?}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_render_gives_the_same_as_the_visible_part_moves() -> Result<(), Box<dyn Error>> {
        let (size, workers) = ((401, 299), Workers::all());
        let stage = KeptStage::develop(&sensor_of(size, Turn::Clockwise)?, &settings()?, &workers)?;
        let light = ChosenLight::new(4000.0, 0.0).map(WhiteBalanceSetting::Light)?;
        let warmer = SensorStage {
            white_balance: light,
            ..settings()?
        };
        let chain = chain(0.3, 2)?;
        for (settings, selected) in [
            (settings()?, Step::Edit(4)),
            (settings()?, Step::Edit(0)),
            (warmer, Step::SensorStage),
        ] {
            let mut images = KeptImages::default();
            // A small part inside the last needs nothing new. One outside it does.
            for (left, top, width, height) in [
                (150, 100, 90, 70),
                (160, 110, 40, 30),
                (155, 100, 80, 70),
                (170, 100, 90, 70),
                (0, 0, 401, 299),
                (311, 229, 90, 70),
            ] {
                let part = Part {
                    left,
                    top,
                    width,
                    height,
                };
                let quick = Quick {
                    size,
                    part,
                    ..quick(&settings, &chain, selected)
                };
                let found = images.render(&stage, &quick, usize::MAX, &workers)?;
                let alone = KeptImages::default().render(&stage, &quick, 0, &workers)?;
                assert!(found == alone, "{selected:?}, {part:?}");
                assert!(!images.images.is_empty());
            }
        }
        Ok(())
    }

    #[test]
    fn test_plan_widens_for_every_edit_that_looks_around() -> Result<(), Box<dyn Error>> {
        let (size, settings, workers) = ((401, 299), settings()?, Workers::all());
        let stage = KeptStage::develop(&sensor_of(size, Turn::None)?, &settings, &workers)?;
        let sharpening = Edit::new(EditKind::Sharpening(Sharpening::default()));
        let skipped = Edit {
            enabled: false,
            ..sharpening.clone()
        };
        let chain = EditChain {
            edits: vec![sharpening.clone(), exposure(0.0)?, skipped, sharpening],
        };
        let [last, before, first] = [(100, 150, 10, 10), (38, 88, 134, 134), (0, 26, 234, 258)]
            .map(|(left, top, width, height)| Part {
                left,
                top,
                width,
                height,
            });
        let quick = Quick {
            size,
            part: last,
            ..quick(&settings, &chain, Step::Edit(0))
        };
        let parts = quick.plan(stage.framing(), size).parts;
        assert_eq!(parts, [first, before, before, last]);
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
