//! Everything about a photo that the user can change.

use crate::develop::SensorStage;
use crate::edit::EditChain;
use crate::export::ExportSettings;
use crate::frame::Framing;
use crate::sensor::SensorValues;

/// Everything about a photo that the user can change. A project keeps it, and a preset gives the same for other
/// photos.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// The settings of the sensor stage.
    pub sensor_stage: SensorStage,
    /// The edits after it, skipped ones included.
    pub chain: EditChain,
    /// How to export the photo.
    pub export: ExportSettings,
}

/// A step of the processing that the user can select.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The sensor stage.
    SensorStage,
    /// The edit at this place in the chain, skipped ones counted.
    Edit(usize),
}

impl Step {
    /// The step to select first in this state: the first edit, or the sensor stage if there is none.
    pub fn first(state: &State) -> Self {
        match state.chain.edits.as_slice() {
            [] => Self::SensorStage,
            _ => Self::Edit(0),
        }
    }
}

impl State {
    /// The state that a photo opens with when no preset is applied, given how many stops above white its file can
    /// record, and before its framing is known.
    pub fn starting(highlight_room: f32) -> Self {
        Self {
            chain: EditChain::starting(highlight_room),
            ..Self::default()
        }
    }

    /// The state that the photo with these sensor values opens with when no preset is applied. One that was cropped in
    /// the camera has that frame.
    pub fn opening(sensor: &SensorValues) -> Self {
        Self::starting(sensor.calibration().highlight_room).suited_to(&Framing::of(sensor))
    }

    /// The state that a preset gives a photo with this framing. A ratio follows the photo's orientation, and a photo that
    /// was cropped in the camera keeps that frame if the preset has no compose edit.
    pub fn suited_to(self, framing: &Framing) -> Self {
        self.applied_over(&EditChain::default(), framing)
    }

    /// The same for a photo that has the edits `own`. If the preset has no compose edit, the photo keeps its own ones, at the
    /// end of the chain. Only if it has none either does a photo that was cropped in the camera get that frame.
    pub fn applied_over(self, own: &EditChain, framing: &Framing) -> Self {
        Self {
            chain: self.chain.suited_to(framing, own),
            ..self
        }
    }
}
