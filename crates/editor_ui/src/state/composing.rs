//! The window while a compose edit is in use: what is made and shown of the photo then, and how large.

use editor_core::frame::Frame;
use editor_core::placing::Placing;
use editor_core::state::Step;

use super::{Photo, PhotoFile, full_size};
use crate::compose_view::{ComposeView, picture_place};
use crate::picture::Picture;
use crate::previews::Size;
use crate::rendering::Look;
use crate::strip::{Share, WHOLE};
use crate::zoom::{Anchor, Zoom};

/// The zoom while a compose edit is in use. The photo's own stays as it is meanwhile.
#[derive(Debug, Default)]
pub(super) struct Composing {
    zoom: Zoom,
    /// The place in the chain of the edit that it is for.
    edit: Option<usize>,
    /// What holds the photo while its angle changes, and until the picture of the last angle is there.
    held: Option<Held>,
}

/// A place in the whole upright photo that stays where it is seen while the photo turns.
#[derive(Debug, Clone, Copy)]
struct Held {
    place: [f64; 2],
    anchor: Anchor,
    /// Whether the slider or the pointer is still turning the photo.
    is_turning: bool,
}

impl Held {
    /// Where its place is in a picture with this frame, in pixels from the top left corner.
    fn place_in(&self, frame: &Frame) -> [f64; 2] {
        picture_place(frame, self.place)
    }
}

impl Photo {
    /// The compose edit in use, in its place in the chain. `None` if none is, as without a project.
    fn placing(&self) -> Option<Placing> {
        match &self.file {
            PhotoFile::Project(editing) => editing.placing(),
            PhotoFile::Raw(_) => None,
        }
    }

    /// How the photo is to be shown. While a compose edit is in use, that is with all that there is to place its frame in. So it
    /// stays the same while only the frame changes.
    pub(super) fn look(&self) -> Look {
        let look = Look::from(self.file.state());
        let (Some(placing), Step::Edit(at)) = (self.placing(), self.file.selected()) else {
            return look;
        };
        let chain = look.chain.opened(at, placing.framing());
        Look {
            chain: chain.unwrap_or(look.chain),
            ..look
        }
    }

    /// Shows all of the photo if another compose edit came into use.
    pub(super) fn fit_for_composing(&mut self) {
        let edit = self.placing().and(match self.file.selected() {
            Step::Edit(at) => Some(at),
            Step::SensorStage => None,
        });
        if self.composing.edit != edit {
            self.composing = Composing {
                edit,
                ..Composing::default()
            };
        }
    }

    /// Holds the photo on the screen while its angle changes, so that it turns around the pivot, or else around the middle of its frame,
    /// without getting larger or smaller. `frame` is that of the newest picture, and `wanted` the one to make.
    ///
    /// Once the movement is over, the photo is fitted into its area again, or kept within its edges, together with the picture made for
    /// that. Until then, the last one stays where it was.
    pub(super) fn hold_while_turning(&mut self, frame: &Frame, wanted: &Frame, room: Size) {
        let PhotoFile::Project(editing) = &self.file else {
            return;
        };
        if !(frame.is_open() && wanted.is_open()) {
            self.composing.held = None;
            return;
        }
        let is_turning = editing.is_turning();
        let last = self.composing.held;
        let has_begun = is_turning && last.is_none_or(|held| !held.is_turning);
        if has_begun || (last.is_none() && frame != wanted) {
            let place = editing.still_place();
            self.composing.held = place.map(|place| {
                let zoom = self.shown_zoom(frame);
                let anchor = zoom.anchor(picture_place(frame, place), full_size(*frame), room);
                Held {
                    place,
                    anchor,
                    is_turning,
                }
            });
        }
        let Some(held) = &mut self.composing.held else {
            return;
        };
        held.is_turning = is_turning;
        if !is_turning {
            let at = held.place_in(wanted);
            let (zoom, full) = (&mut self.composing.zoom, full_size(*wanted));
            zoom.let_go(held.anchor, at, full, room);
        }
    }

    /// Lets go of the photo if the picture shown last, which has this frame and is this large, is the one to show with the frame `wanted` in the
    /// size `size`. Gives whether it is still held until that one is there.
    pub(super) fn is_waiting_for(
        &mut self,
        shown: (&Frame, Size),
        wanted: &Frame,
        size: Size,
    ) -> bool {
        let (frame, (width, height)) = shown;
        // A quick preview can have half the width and height.
        let is_side = |side: u32, size: u32| side == size || (2 * side).abs_diff(size) <= 2;
        let is_shown = frame == wanted && is_side(width, size.0) && is_side(height, size.1);
        let held = &mut self.composing.held;
        held.take_if(|held| is_shown && !held.is_turning);
        held.is_some_and(|held| !held.is_turning)
    }

    /// How large the next picture is to be shown, which has this frame, and which part of it.
    pub(super) fn wanted_zoom(&self, frame: &Frame) -> Zoom {
        if !frame.is_open() {
            return self.zoom;
        }
        let held = self.composing.held.filter(|held| held.is_turning);
        self.held_zoom(held, frame)
    }

    /// How large the newest picture is shown, which has this frame, and which part of it.
    pub(super) fn shown_zoom(&self, frame: &Frame) -> Zoom {
        if frame.is_open() {
            self.held_zoom(self.composing.held, frame)
        } else {
            self.zoom
        }
    }

    fn held_zoom(&self, held: Option<Held>, frame: &Frame) -> Zoom {
        let zoom = self.composing.zoom;
        held.map_or(zoom, |held| zoom.held_by(held.anchor, held.place_in(frame)))
    }

    /// The zoom of a picture with this frame, to change it. `None` while the photo turns, which holds it.
    pub(super) fn zoom_mut(&mut self, frame: &Frame) -> Option<&mut Zoom> {
        if !frame.is_open() {
            return Some(&mut self.zoom);
        }
        // The movement can have begun after the last picture was asked for.
        let is_turning = match &self.file {
            PhotoFile::Project(editing) => editing.is_turning(),
            PhotoFile::Raw(_) => false,
        };
        if is_turning {
            return None;
        }
        self.composing.held = None;
        Some(&mut self.composing.zoom)
    }

    /// The frame of the compose edit in use in a picture that was made for it, perhaps at an earlier angle.
    fn frame_in(&self, placing: &Placing, shown: &Frame) -> Option<Frame> {
        let pivot = match &self.file {
            PhotoFile::Project(editing) => editing.pivot(),
            PhotoFile::Raw(_) => None,
        };
        match pivot {
            Some(pivot) => placing.frame_around(pivot, shown),
            None => placing.frame_in(shown),
        }
    }

    /// Which place of the whole upright photo is at this one of the newest picture, in pixels from its top left corner.
    pub(super) fn photo_place(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        let frame = self.developed.as_ref()?.shown_frame();
        let (left, top) = (frame.part().left as f64, frame.part().top as f64);
        Some(frame.pose().to_photo([x + left, y + top]))
    }

    /// What lies over a picture with this frame. `None` if it is not one of the compose edit in use.
    pub(super) fn compose_view(&self, shown: &Frame) -> Option<ComposeView> {
        let placing = self.placing()?;
        let PhotoFile::Project(editing) = &self.file else {
            return None;
        };
        let frame = self.frame_in(&placing, shown)?;
        let is_applied = editing.selected_edit().is_some_and(|edit| edit.enabled);
        let (left, top) = (shown.part().left as f64, shown.part().top as f64);
        let area = placing.area_in(shown.pose());
        Some(ComposeView {
            area: area.map(|[x, y]| [x - left, y - top]),
            frame: shown.part_of(&frame).filter(|_| is_applied),
            is_proposal: placing.is_proposal(),
            guide: placing.edit().guide(),
            pivot: editing.pivot().map(|pivot| picture_place(shown, pivot)),
            is_turning: editing.is_turning(),
        })
    }

    /// The part of each edit's picture in the strip that is to be seen, where `picture` gives that of the edit with this number.
    /// `None` for one that has no such part until it is made again.
    pub(super) fn strip_parts<'a>(
        &'a self,
        picture: impl Fn(usize) -> Option<&'a Picture> + 'a,
    ) -> impl Iterator<Item = Option<Share>> + 'a {
        let framing = self.framing();
        let frames = self.file.state().chain.frames(&framing);
        let placing = self.placing();
        frames.into_iter().enumerate().map(move |(at, frame)| {
            let shown = picture(at)?.frame();
            if !shown.is_open() {
                return Some(WHOLE);
            }
            // The picture can have been made for another angle.
            let part = shown.part_of(&frame).or_else(|| {
                let frame = self.frame_in(placing.as_ref()?, &shown)?;
                shown.part_of(&frame)
            })?;
            let (width, height) = shown.size();
            let (width, height) = (width as f32, height as f32);
            Some([
                part.left as f32 / width,
                part.top as f32 / height,
                part.width as f32 / width,
                part.height as f32 / height,
            ])
        })
    }
}
