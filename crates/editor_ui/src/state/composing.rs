//! The window while a compose edit is in use: what is made and shown of the photo then, and how large.

use editor_core::frame::Frame;
use editor_core::placing::Placing;
use editor_core::state::Step;

use super::{Photo, PhotoFile};
use crate::compose_view::ComposeView;
use crate::picture::Picture;
use crate::rendering::Look;
use crate::strip::{Share, WHOLE};
use crate::zoom::Zoom;

/// The zoom while a compose edit is in use. The photo's own stays as it is meanwhile.
#[derive(Debug, Default)]
pub(super) struct Composing {
    zoom: Zoom,
    /// The place in the chain of the edit that it is for.
    edit: Option<usize>,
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
                zoom: Zoom::default(),
                edit,
            };
        }
    }

    /// How large a picture with this frame is shown, and which part of it.
    pub(super) fn zoom_of(&self, frame: &Frame) -> Zoom {
        if frame.is_open() {
            self.composing.zoom
        } else {
            self.zoom
        }
    }

    /// The same, to change it.
    pub(super) fn zoom_mut(&mut self, frame: &Frame) -> &mut Zoom {
        if frame.is_open() {
            &mut self.composing.zoom
        } else {
            &mut self.zoom
        }
    }

    /// What lies over a picture with this frame. `None` if it is not one of the compose edit in use.
    pub(super) fn compose_view(&self, shown: &Frame) -> Option<ComposeView> {
        let placing = self.placing()?;
        let PhotoFile::Project(editing) = &self.file else {
            return None;
        };
        let frame = placing.frame_in(shown)?;
        let is_applied = editing.selected_edit().is_some_and(|edit| edit.enabled);
        let (left, top) = (shown.part().left as f64, shown.part().top as f64);
        let area = placing.area_in(shown.pose());
        Some(ComposeView {
            area: area.map(|[x, y]| [x - left, y - top]),
            frame: shown.part_of(&frame).filter(|_| is_applied),
            is_proposal: placing.is_proposal(),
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
                let frame = placing.as_ref()?.frame_in(&shown)?;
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
