//! The way of an image through a chain of edits: the frame after each, and which pixels each needs from the one before.
//!
//! An edit can read pixels around each one that it makes, and a compose edit can turn the image. So what is needed is found by going back
//! from the last edit.

use crate::edit::EditKind;
use crate::error::Abandoned;
use crate::frame::{Frame, Framed, Framing};
use crate::image::{Image, Oklab};
use crate::part::Part;
use crate::reduce::{Grid, Pixels};
use crate::turning::Turning;
use crate::workers::Workers;

/// What a chain of edits does to the frame and the angle. Places along it are counted by the edits before them, so there is one
/// more than there are edits.
#[derive(Debug)]
pub(crate) struct Route<'a> {
    edits: Vec<&'a EditKind>,
    /// The frame at each place.
    frames: Vec<Frame>,
    /// How each edit turns the image, if it does.
    turnings: Vec<Option<Turning>>,
}

impl<'a> Route<'a> {
    /// The way through these edits, of a photo with this framing whose image has the frame `start`.
    pub(crate) fn new(
        edits: impl Iterator<Item = &'a EditKind>,
        framing: &Framing,
        start: Frame,
    ) -> Self {
        let edits: Vec<&EditKind> = edits.collect();
        let (mut frames, mut turnings) = (vec![start], Vec::new());
        let mut before = start;
        for edit in &edits {
            let after = edit.frame(framing, &before);
            turnings.push(edit.turning(&before, &after));
            frames.push(after);
            before = after;
        }
        Self {
            edits,
            frames,
            turnings,
        }
    }

    /// The edits.
    pub(crate) fn edits(&self) -> &[&'a EditKind] {
        &self.edits
    }

    /// The frame after the last edit.
    pub(crate) fn last(&self) -> Frame {
        self.frames[self.edits.len()]
    }

    /// The pixels needed at each place for these at the end.
    pub(crate) fn needed(&self, end: Pixels) -> Vec<Pixels> {
        self.going_back(end, |edit, after| after.widened(edit))
    }

    /// The same if nothing but what sets the frame is applied from this place on. Places before it get what it needs.
    pub(crate) fn needed_to_frame(&self, end: Pixels) -> Vec<Pixels> {
        self.going_back(end, |_, after| after)
    }

    fn going_back(&self, end: Pixels, needed: impl Fn(&EditKind, Pixels) -> Pixels) -> Vec<Pixels> {
        let mut places = vec![end];
        let mut after = end;
        for (edit, turning) in self.edits.iter().zip(&self.turnings).rev() {
            after = match turning {
                Some(turning) => turning.needed(&after),
                None => needed(edit, after),
            };
            places.push(after);
        }
        places.reverse();
        places
    }

    /// Applies the edit with this number, counted from 0, to an image that has the pixels `from`, for those `to` after it.
    /// Gives the image with those that it then has: `to` if the edit turns it, and otherwise all of `from`.
    pub(crate) fn apply(
        &self,
        number: usize,
        image: Image<Oklab>,
        from: &Pixels,
        to: &Pixels,
        workers: &Workers,
    ) -> Result<(Image<Oklab>, Part), Abandoned> {
        match &self.turnings[number] {
            Some(turning) => Ok((turning.apply(image, from, to, workers)?, to.part)),
            None => {
                let image = self.edits[number].apply(image, to.grid.reduction(), workers)?;
                Ok((image, from.part))
            }
        }
    }

    /// The parts of the full-size image needed at each place, so that there is the frame at the end. `shown` gives what is to be
    /// seen of the image at a place besides.
    pub(crate) fn full_size(&self, shown: impl Fn(usize) -> Option<Part>) -> Vec<Part> {
        let last = self.edits.len();
        let with_shown = |place: usize, part: Part| {
            let shown = shown(place);
            shown.map_or(part, |shown| part.joined(&shown))
        };
        let mut part = with_shown(last, self.last().part());
        let mut parts = vec![part];
        for number in (0..last).rev() {
            let after = self.full_pixels(number + 1, part);
            let before = match &self.turnings[number] {
                Some(turning) => turning.needed(&after),
                None => after.widened(self.edits[number]),
            };
            part = with_shown(number, before.part);
            parts.push(part);
        }
        parts.reverse();
        parts
    }

    /// Applies the edit with this number to a full-size image, for this part after it.
    pub(crate) fn apply_framed(
        &self,
        number: usize,
        framed: Framed,
        part: Part,
        workers: &Workers,
    ) -> Result<Framed, Abandoned> {
        let from = self.full_pixels(number, framed.has);
        let to = self.full_pixels(number + 1, part);
        let (image, has) = self.apply(number, framed.image, &from, &to, workers)?;
        Ok(Framed {
            image,
            has,
            framing: framed.framing,
            frame: self.frames[number + 1],
        })
    }

    /// Applies all edits to a full-size image, and leaves out what only they needed if one turns it.
    pub(crate) fn apply_all(
        &self,
        mut framed: Framed,
        workers: &Workers,
    ) -> Result<Framed, Abandoned> {
        let parts = self.full_size(|_| None);
        for (number, part) in parts[1..].iter().enumerate() {
            framed = self.apply_framed(number, framed, *part, workers)?;
        }
        Ok(framed)
    }

    /// The frame at this place.
    pub(crate) fn frame(&self, place: usize) -> Frame {
        self.frames[place]
    }

    /// This part of the full-size image at a place.
    fn full_pixels(&self, place: usize, part: Part) -> Pixels {
        Pixels {
            grid: Grid::full(self.frames[place].pose().size()),
            part,
        }
    }
}

impl Pixels {
    /// What this edit needs to make them, if it does not turn the image.
    fn widened(&self, edit: &EditKind) -> Self {
        // Beyond the frame there are more of the photo's pixels, and an edit needs those too.
        let margin = edit.margin(self.grid.reduction());
        Self {
            grid: self.grid,
            part: self.part.widened(margin, self.grid.whole()),
        }
    }
}
