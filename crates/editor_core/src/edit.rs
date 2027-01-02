//! The edit chain: what is done to a photo after the sensor stage, in order.
//!
//! An edit of a new kind gets a module with its settings, versions and processing, and a place in
//! [`EditKind`].

use crate::compose::{Compose, Guide, Ratio};
use crate::error::Abandoned;
use crate::exposure::Exposure;
use crate::frame::{Frame, Framed, Framing};
use crate::image::{Image, Oklab};
use crate::placing::Placing;
use crate::route::Route;
use crate::sharpening::Sharpening;
use crate::state::{State, Step};
use crate::tone_curve::ToneCurve;
use crate::turning::Turning;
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
    /// Sets the frame.
    Compose(Compose),
}

impl EditKind {
    /// Applies the edit to every pixel, those outside the frame too. Each pixel of `image` is `reduction` pixels of the full-size image wide and high: 1, except
    /// in a quick preview. Turning the image is left to [`turning`](Self::turning).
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
            Self::Compose(_) => Ok(image),
        }
    }

    /// How far the edit looks: a pixel of the result depends on no pixel of the image further away than this, across
    /// or down. So a part of the image gives exactly the same pixels as the whole, except for those closer than this to
    /// an edge where the image goes on. It must not depend on the settings that a control moves. Where the edit turns the image, that
    /// says what it needs instead.
    pub(crate) fn margin(&self, reduction: f32) -> usize {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) | Self::Compose(_) => 0,
            Self::Sharpening(_) => Sharpening::margin(reduction),
        }
    }

    /// The frame after the edit, in a photo with this framing that has the frame `before`.
    pub(crate) fn frame(&self, framing: &Framing, before: &Frame) -> Frame {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) | Self::Sharpening(_) => *before,
            Self::Compose(compose) => compose.frame(framing, before),
        }
    }

    /// How the edit turns the image, given the frame before and the one that [`frame`](Self::frame) gives. `None` if it
    /// does not.
    pub(crate) fn turning(&self, before: &Frame, after: &Frame) -> Option<Turning> {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) | Self::Sharpening(_) => None,
            Self::Compose(compose) => compose.turning(before, after),
        }
    }

    /// What the user has to do before the edit can do all that its settings ask for. `None` if nothing.
    fn need(&self) -> Option<Need> {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) | Self::Sharpening(_) => None,
            Self::Compose(compose) => compose.is_waiting().then(|| Need::Frame(compose.ratio())),
        }
    }

    /// Whether this kind of edit sets the frame and the angle, which is all that it does.
    pub fn sets_frame(&self) -> bool {
        matches!(self, Self::Compose(_))
    }

    /// The guide that is drawn while the edit is in use. `None` if this kind of edit has none.
    pub fn guide(&self) -> Option<Guide> {
        match self {
            Self::Exposure(_) | Self::ToneCurve(_) | Self::Sharpening(_) => None,
            Self::Compose(compose) => Some(compose.guide()),
        }
    }

    /// Whether the settings are such that the edit gives every image back as it was, to the bit, and with its frame.
    fn changes_nothing(&self) -> bool {
        match self {
            Self::Exposure(exposure) => exposure.stops() == 0.0,
            Self::ToneCurve(curve) => curve.changes_nothing(),
            Self::Sharpening(sharpening) => sharpening.settings().amount == 0.0,
            // Whether it does depends on the photo.
            Self::Compose(_) => false,
        }
    }
}

/// Something that an edit waits for, and only the user can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// Where the frame with this ratio lies. Until then, the photo keeps its frame as shot.
    Frame(Ratio),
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

    /// What the edit waits for. `None` if nothing, as for every edit that is not enabled.
    pub fn need(&self) -> Option<Need> {
        self.kind.need().filter(|_| self.enabled)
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

    /// Whether it has a compose edit, skipped ones included.
    pub fn has_compose(&self) -> bool {
        self.edits.iter().any(|edit| edit.kind.sets_frame())
    }

    /// The guide of the last compose edit, skipped ones included. `None` if there is no such edit.
    pub(crate) fn guide(&self) -> Option<Guide> {
        let mut edits = self.edits.iter().rev();
        edits.find_map(|edit| edit.kind.guide())
    }

    /// The chain without any guide. It gives the same image, so chains that differ in nothing but their guides are the same
    /// without them.
    pub fn without_guides(&self) -> Self {
        let mut chain = self.clone();
        for edit in &mut chain.edits {
            if let EditKind::Compose(compose) = &mut edit.kind {
                *compose = compose.with_guide(Guide::None);
            }
        }
        chain
    }

    /// The frame after every enabled edit, of a photo with this framing.
    pub fn frame(&self, framing: &Framing) -> Frame {
        self.route(framing, Frame::whole(framing.size())).last()
    }

    /// The chain to show while the compose edit at this place is in use, in a photo with this framing: with all that there is
    /// to place its frame in, turned by its angle if it is enabled. Later compose edits are skipped, since they would turn and cut that.
    /// The chain stays the same while only the frame changes. `None` if there is no compose edit there.
    ///
    /// It is only to be shown. The corners of a turned picture then lie outside the photo.
    pub fn opened(&self, at: usize, framing: &Framing) -> Option<Self> {
        let placing = Placing::new(self, at, framing)?;
        // An edit that finds no room for a frame does not turn the photo either.
        let angle = if self.edits[at].enabled && placing.is_turned() {
            placing.edit().angle()
        } else {
            0.0
        };
        let mut chain = self.clone();
        chain.edits[at] = Edit::new(EditKind::Compose(placing.edit().opened(angle)));
        for later in &mut chain.edits[at + 1..] {
            later.enabled &= !later.kind.sets_frame();
        }
        Some(chain)
    }

    /// The frame after each edit, skipped ones included, in a photo with this framing.
    pub fn frames(&self, framing: &Framing) -> Vec<Frame> {
        let route = self.route(framing, Frame::whole(framing.size()));
        let mut applied = 0;
        let frames = self.edits.iter().map(|edit| {
            applied += usize::from(edit.enabled);
            route.frame(applied)
        });
        frames.collect()
    }

    /// The way of an image through the enabled edits, which has the frame `start` before them.
    pub(crate) fn route(&self, framing: &Framing, start: Frame) -> Route<'_> {
        let enabled = self.edits.iter().filter(|edit| edit.enabled);
        Route::new(enabled.map(|edit| &edit.kind), framing, start)
    }

    /// The enabled edits that wait for the user, as their places in the chain, and what each needs.
    pub fn waiting(&self) -> impl Iterator<Item = (usize, Need)> {
        let edits = self.edits.iter().enumerate();
        edits.filter_map(|(at, edit)| edit.need().map(|need| (at, need)))
    }

    /// The chain cut off after this step, but for the later edits that set the frame: what gives the image after the step
    /// in the finished photo's frame.
    pub fn cut_off(&self, after: Step) -> Self {
        let length = match after {
            Step::SensorStage => 0,
            Step::Edit(at) => (at + 1).min(self.edits.len()),
        };
        let (before, later) = self.edits.split_at(length);
        let framing = later.iter().filter(|edit| edit.kind.sets_frame());
        Self {
            edits: before.iter().chain(framing).cloned().collect(),
        }
    }

    /// The chain of a preset or a start, made to suit a photo with this framing. A ratio follows the photo's
    /// orientation. If it has no compose edit, those of the photo's state `own` are added at the end, as far as there is room. If there is
    /// none either and the photo was cropped in the camera, one that is as shot is added, with the guide last used on the photo.
    pub(crate) fn suited_to(mut self, framing: &Framing, own: &State) -> Self {
        for edit in &mut self.edits {
            if let EditKind::Compose(compose) = &mut edit.kind {
                *compose = compose.suited_to(framing);
            }
        }
        if !self.has_compose() {
            let edits = own.chain.edits.iter();
            let mut added: Vec<Edit> = edits.filter(|e| e.kind.sets_frame()).cloned().collect();
            if added.is_empty() && framing.is_cropped() {
                let compose = Compose::default().with_guide(own.next_guide());
                added.push(Edit::new(EditKind::Compose(compose)));
            }
            // One edit more than allowed would make a project that cannot be opened.
            added.truncate(Self::MAX_EDITS.saturating_sub(self.edits.len()));
            self.edits.append(&mut added);
        }
        self
    }

    /// Applies every enabled edit to the sensor stage's image, in order. Until one turns it, nothing outside the frame is left out.
    ///
    /// # Errors
    ///
    /// When the work was abandoned.
    pub fn apply(&self, framed: Framed, workers: &Workers) -> Result<Framed, Abandoned> {
        let route = self.route(&framed.framing, framed.frame);
        route.apply_all(framed, workers)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::compose::{ChosenRatio, Guide, Placed};
    use crate::part::Part;
    use crate::sensor::AspectRatio;
    use crate::sharpening::SharpeningSettings;

    fn exposure(stops: f32) -> Result<Edit, Box<dyn Error>> {
        Ok(Edit::new(EditKind::Exposure(Exposure::new(1, stops)?)))
    }

    /// An image of two pixels, from a camera that was set to square photos.
    fn image() -> Result<Framed, Box<dyn Error>> {
        let pixels = vec![[0.5, 0.1, -0.1], [1.5, 0.0, 0.2]];
        Ok(Framed::new(
            Image::new(2, pixels).ok_or("no image")?,
            SQUARE,
        ))
    }

    const SQUARE: AspectRatio = AspectRatio {
        width: 1,
        height: 1,
    };

    fn compose(ratio: &str) -> Result<Edit, Box<dyn Error>> {
        let ratio = match ChosenRatio::parse(ratio) {
            Some(ratio) => Ratio::Of(ratio),
            None => Ratio::AsShot,
        };
        let compose = Compose::new(1, ratio, Guide::None)?;
        Ok(Edit::new(EditKind::Compose(compose)))
    }

    #[test]
    fn test_apply_uses_every_edit() -> Result<(), Box<dyn Error>> {
        let chain = EditChain {
            edits: vec![exposure(3.0)?, exposure(-3.0)?, exposure(3.0)?],
        };
        let edited = chain.apply(image()?, &Workers::all())?;
        assert_eq!(edited.image().pixels(), [[1.0, 0.2, -0.2], [3.0, 0.0, 0.4]]);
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
            (compose("as shot")?, true),
            (
                Edit {
                    enabled: false,
                    ..compose("as shot")?
                },
                false,
            ),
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
        let [dark, bright] = [edited.image().pixels()[0][0], edited.image().pixels()[1][0]];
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

    #[test]
    fn test_sharpening_inside_the_frame_equals_sharpening_all_and_cutting()
    -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let pixels = (0..150 * 100).map(|at| {
            let light = (at * 7919 % 1009) as f32 / 1009.0;
            [light, 0.1 * light, -0.05]
        });
        let image = Image::<Oklab>::new(150, pixels.collect()).ok_or("no image")?;
        let strong = SharpeningSettings {
            detail_size: 3.0,
            noise_threshold: 0.0,
            ..SharpeningSettings::default()
        };
        let sharpening = Edit::new(EditKind::Sharpening(Sharpening::new(1, strong)?));
        let chain = |edits| EditChain { edits };
        let framed = || Framed::new(image.clone(), SQUARE);
        let whole = chain(vec![sharpening.clone()]).apply(framed(), &workers)?;
        let frame = framed().framing.as_shot();
        assert_eq!(frame.size(), (100, 100));
        let expected = whole.image().part(&frame, &workers)?;
        for edits in [
            vec![compose("as shot")?, sharpening.clone()],
            vec![sharpening.clone(), compose("as shot")?],
            vec![compose("as shot")?, sharpening.clone(), compose("as shot")?],
        ] {
            let edited = chain(edits).apply(framed(), &workers)?;
            // Nothing outside the frame is lost or changed either.
            assert_eq!(edited.image(), whole.image());
            assert_eq!(edited.frame().part(), frame);
            assert!(edited.cut(&workers)? == expected);
        }
        // Without what lies beyond the frame, its edges come out different.
        let cut = Framed::new(framed().image.part(&frame, &workers)?, SQUARE);
        let cut = chain(vec![sharpening]).apply(cut, &workers)?;
        assert!(cut.cut(&workers)? != expected);
        Ok(())
    }

    /// A compose edit that turns by this angle, with the frame placed here.
    fn turned(angle: f32, center: [f64; 2], size: [f64; 2]) -> Result<Edit, Box<dyn Error>> {
        let compose = Compose::default().with_angle(angle)?;
        let compose = compose.with_placed(Some(Placed::new(center, size)?));
        Ok(Edit::new(EditKind::Compose(compose)))
    }

    /// An image of 90 x 60 pixels, all different.
    fn busy() -> Result<Framed, Box<dyn Error>> {
        let pixels = (0..90 * 60).map(|at| [(at * 7919 % 1009) as f32 / 700.0, 0.02, -0.01]);
        let image = Image::new(90, pixels.collect()).ok_or("no image")?;
        let as_shot = AspectRatio {
            width: 3,
            height: 2,
        };
        Ok(Framed::new(image, as_shot))
    }

    #[test]
    fn test_four_quarter_turns_give_back_the_photo() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let quarter = |angle| -> Result<Edit, Box<dyn Error>> {
            let compose = Compose::default().with_angle(angle)?;
            Ok(Edit::new(EditKind::Compose(compose)))
        };
        for angle in [90.0, -90.0] {
            for count in 1..=4 {
                let edits = vec![quarter(angle)?; count];
                let cut = EditChain { edits }
                    .apply(busy()?, &workers)?
                    .cut(&workers)?;
                // Nothing is lost on the way.
                let is_upright = count % 2 == 0;
                assert_eq!(cut.width(), if is_upright { 90 } else { 60 });
                assert_eq!(cut.pixels().len(), 90 * 60);
                assert_eq!(cut == busy()?.image, count == 4, "{angle}, {count}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_sharpening_after_a_turn_reads_beyond_the_frame() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let strong = SharpeningSettings {
            detail_size: 3.0,
            noise_threshold: 0.0,
            ..SharpeningSettings::default()
        };
        let sharpening = Edit::new(EditKind::Sharpening(Sharpening::new(1, strong)?));
        for (angle, center) in [
            (10.0, [45.0, 30.0]),
            (10.0, [0.0, 0.0]),
            (45.0, [90.0, 60.0]),
            (-90.0, [90.0, 0.0]),
        ] {
            // All of the turned image, as a larger frame needs it, gives the same pixels.
            let compose = turned(angle, center, [30.0, 20.0])?;
            let edits = vec![compose.clone(), sharpening.clone()];
            let found = EditChain { edits }.apply(busy()?, &workers)?;
            let (frame, size) = (found.frame, found.frame.pose().size());
            assert!(found.has.holds(&frame.part()));
            let chain = EditChain {
                edits: vec![compose],
            };
            let route = chain.route(&found.framing, Frame::whole((90, 60)));
            let all = route.apply_framed(0, busy()?, Part::whole(size), &workers)?;
            let EditKind::Sharpening(sharpening) = &sharpening.kind else {
                return Err("another edit".into());
            };
            let all = sharpening.apply(all.image, 1.0, &workers)?;
            let expected = all.part(&frame.part(), &workers)?;
            assert!(found.cut(&workers)? == expected, "{angle}");
        }
        Ok(())
    }

    #[test]
    fn test_second_compose_edit_stays_inside_the_first() -> Result<(), Box<dyn Error>> {
        let framing = busy()?.framing;
        let first = turned(20.0, [40.0, 30.0], [30.0, 24.0])?;
        let edits = vec![first.clone()];
        let before = EditChain { edits }.frame(&framing);
        for angle in [0.0, 5.0, 90.0, -45.0, 180.0] {
            for center in [[45.0, 30.0], [0.0, 0.0], [90.0, 0.0], [40.0, 30.0]] {
                for size in [[90.0, 60.0], [10.0, 8.0], [5.0, 60.0]] {
                    let second = turned(angle, center, size)?;
                    let edits = vec![first.clone(), exposure(1.0)?, second];
                    let after = EditChain { edits }.frame(&framing);
                    let (part, area) = (after.part(), before.part());
                    for x in [part.left, part.right()] {
                        for y in [part.top, part.bottom()] {
                            let place = after.pose().to_photo([x as f64, y as f64]);
                            let [x, y] = before.pose().from_photo(place);
                            let across = area.left as f64 - 1e-6..=area.right() as f64 + 1e-6;
                            let down = area.top as f64 - 1e-6..=area.bottom() as f64 + 1e-6;
                            assert!(
                                across.contains(&x) && down.contains(&y),
                                "{angle}, {size:?}"
                            );
                        }
                    }
                }
            }
        }
        // Turned back, it is upright again.
        let edits = vec![first, turned(-20.0, [40.0, 30.0], [10.0, 8.0])?];
        let back = EditChain { edits }.frame(&framing);
        assert_eq!(back.size(), (10, 8));
        assert_eq!(back.photo_pixel((5, 4)), (40, 30));
        Ok(())
    }

    #[test]
    fn test_a_place_stays_on_the_same_part_of_the_picture() -> Result<(), Box<dyn Error>> {
        // One bright pixel in the dark, which is at this place of the photo.
        let (column, row) = (52, 23);
        let pixels = (0..90 * 60).map(|at| {
            let is_marked = at == row * 90 + column;
            [if is_marked { 1.0 } else { 0.1 }, 0.0, 0.0]
        });
        let as_shot = busy()?.framing.ratio_as_shot();
        let image = Image::new(90, pixels.collect()).ok_or("no image")?;
        let marked = || Framed::new(image.clone(), as_shot);
        let place = [column as f64 + 0.5, row as f64 + 0.5];
        for (angle, center) in [
            (0.0, [45.0, 30.0]),
            (4.0, [45.0, 30.0]),
            (4.0, [55.0, 20.0]),
            (-38.0, [55.0, 25.0]),
            (90.0, [50.0, 25.0]),
            (-175.5, [60.0, 30.0]),
        ] {
            let edits = vec![turned(angle, center, [30.0, 20.0])?];
            let edited = EditChain { edits }.apply(marked(), &Workers::all())?;
            let frame = edited.frame();
            let [x, y] = frame.pose().from_photo(place);
            let cut = edited.cut(&Workers::all())?;
            let light = |at: usize| cut.pixels()[at][0];
            let brightest = (0..cut.pixels().len()).max_by(|a, b| light(*a).total_cmp(&light(*b)));
            let at = brightest.ok_or("no pixel")?;
            let (left, top) = (at % cut.width(), at / cut.width());
            let found_x = (frame.part().left + left) as f64 + 0.5;
            let found_y = (frame.part().top + top) as f64 + 0.5;
            assert!(
                (found_x - x).hypot(found_y - y) < 0.75,
                "{angle}, {center:?}"
            );
            assert_eq!(frame.photo_pixel((left, top)), (column, row), "{angle}");
        }
        Ok(())
    }

    #[test]
    fn test_waiting_edit_does_not_turn_the_photo() -> Result<(), Box<dyn Error>> {
        let framing = Framing::new((60, 40), SQUARE);
        let ratio = Ratio::Of(ChosenRatio::new(16, 9).ok_or("no ratio")?);
        let waiting = Compose::new(1, ratio, Guide::None)?.with_angle(30.0)?;
        let chain = |compose| EditChain {
            edits: vec![Edit::new(EditKind::Compose(compose))],
        };
        assert_eq!(chain(waiting).waiting().count(), 1);
        assert_eq!(
            chain(waiting).frame(&framing),
            chain(Compose::default()).frame(&framing)
        );
        let placed = waiting.with_placed(Some(Placed::new([30.0, 20.0], [16.0, 9.0])?));
        assert_eq!(chain(placed).waiting().count(), 0);
        assert_eq!(chain(placed).frame(&framing).size(), (16, 9));
        Ok(())
    }

    #[test]
    fn test_most_edits_that_turn_take_no_more_room() -> Result<(), Box<dyn Error>> {
        let edits: Result<Vec<Edit>, _> = (0..EditChain::MAX_EDITS)
            .map(|at| turned(45.0 + (at % 7) as f32, [1e300, -1e300], [1e300, 1e-300]))
            .collect();
        let chain = EditChain { edits: edits? };
        let edited = chain.apply(busy()?, &Workers::all())?;
        assert!(edited.image().pixels().len() <= 110 * 110);
        assert!(
            edited
                .image()
                .pixels()
                .iter()
                .flatten()
                .all(|value| value.is_finite())
        );
        Ok(())
    }

    #[test]
    fn test_frame_is_full_without_an_enabled_compose_edit() -> Result<(), Box<dyn Error>> {
        let framing = Framing::new((60, 40), SQUARE);
        let skipped = Edit {
            enabled: false,
            ..compose("as shot")?
        };
        for (edits, is_cut) in [
            (vec![], false),
            (vec![exposure(1.0)?, skipped.clone()], false),
            (vec![compose("as shot")?, exposure(1.0)?], true),
            (vec![skipped, compose("3:2")?], true),
        ] {
            let chain = EditChain { edits };
            let expected = if is_cut {
                framing.as_shot()
            } else {
                framing.full()
            };
            assert_eq!(chain.frame(&framing).part(), expected, "{chain:?}");
        }
        Ok(())
    }

    #[test]
    fn test_waiting_names_enabled_edits_without_a_placed_frame() -> Result<(), Box<dyn Error>> {
        let skipped = Edit {
            enabled: false,
            ..compose("1:1")?
        };
        let chain = EditChain {
            edits: vec![
                exposure(1.0)?,
                compose("16:9")?,
                compose("as shot")?,
                skipped,
            ],
        };
        let found: Vec<(usize, Need)> = chain.waiting().collect();
        let ratio = ChosenRatio::new(16, 9).ok_or("no ratio")?;
        assert_eq!(found, [(1, Need::Frame(Ratio::Of(ratio)))]);
        Ok(())
    }

    #[test]
    fn test_suited_to_adds_the_camera_s_crop_only_where_it_is_missing() -> Result<(), Box<dyn Error>>
    {
        let (cropped, plain) = (((60, 40), true), ((40, 40), false));
        for (size, is_cropped) in [cropped, plain] {
            let framing = Framing::new(size, SQUARE);
            let none = State::default();
            let suited = |edits| EditChain { edits }.suited_to(&framing, &none).edits;
            let mut with = vec![exposure(1.0)?];
            if is_cropped {
                with.push(Edit::new(EditKind::Compose(Compose::default())));
            }
            assert_eq!(suited(vec![exposure(1.0)?]), with, "{size:?}");
            // One that is there stays as it is, also if it is skipped.
            let skipped = Edit {
                enabled: false,
                ..compose("as shot")?
            };
            for own in [vec![compose("1:1")?, exposure(1.0)?], vec![skipped]] {
                assert_eq!(suited(own.clone()), own);
            }
            let most = vec![exposure(1.0)?; EditChain::MAX_EDITS];
            assert_eq!(suited(most).len(), EditChain::MAX_EDITS);
        }
        Ok(())
    }

    #[test]
    fn test_suited_to_keeps_the_compose_edits_of_an_open_project() -> Result<(), Box<dyn Error>> {
        let framing = Framing::new((60, 40), SQUARE);
        let skipped = Edit {
            enabled: false,
            ..compose("5:4")?
        };
        let edits = vec![skipped.clone(), exposure(2.0)?, compose("2:3")?];
        let own = State {
            chain: EditChain { edits },
            last_guide: Some(Guide::Thirds),
            ..State::default()
        };
        let suited = |edits| EditChain { edits }.suited_to(&framing, &own).edits;
        // They stay as they are, whatever the photo's orientation.
        let expected = [exposure(1.0)?, skipped, compose("2:3")?];
        assert_eq!(suited(vec![exposure(1.0)?]), expected);
        // The preset's own goes first.
        assert_eq!(suited(vec![compose("2:3")?]), [compose("3:2")?]);
        let most = vec![exposure(1.0)?; EditChain::MAX_EDITS - 1];
        assert_eq!(suited(most).len(), EditChain::MAX_EDITS);
        // One that is added as shot gets the guide last used on the photo.
        let own = State {
            last_guide: Some(Guide::Thirds),
            ..State::default()
        };
        let suited = EditChain::default().suited_to(&framing, &own);
        assert_eq!(suited.guide(), Some(Guide::Thirds));
        Ok(())
    }

    #[test]
    fn test_without_guides_makes_chains_equal_that_differ_in_them() -> Result<(), Box<dyn Error>> {
        let chain = |guide| -> Result<EditChain, Box<dyn Error>> {
            let compose = Compose::default().with_angle(3.0)?.with_guide(guide);
            let compose = Edit::new(EditKind::Compose(compose));
            let edits = vec![compose.clone(), exposure(1.0)?, compose];
            Ok(EditChain { edits })
        };
        let (one, other) = (chain(Guide::Thirds)?, chain(Guide::Diagonals)?);
        assert_ne!(one, other);
        assert_eq!(one.without_guides(), other.without_guides());
        assert_eq!(one.without_guides(), chain(Guide::None)?);
        Ok(())
    }
}
