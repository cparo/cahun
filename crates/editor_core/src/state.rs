//! Everything about a photo that the user can change.

use crate::develop::SensorStage;
use crate::edit::EditChain;
use crate::export::ExportSettings;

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

impl State {
    /// The state that a photo opens with when no preset is applied, given how many stops above white its file can
    /// record.
    pub fn starting(highlight_room: f32) -> Self {
        Self {
            chain: EditChain::starting(highlight_room),
            ..Self::default()
        }
    }
}
