//! Why a baseline could not be compared.

use editor_core::{Abandoned, EditError, SensorError};
use image_export::ExportError;

/// Why a baseline could not be compared or written.
#[derive(Debug, thiserror::Error)]
pub enum BaselineError {
    /// There is no baseline of this name.
    #[error("there is no baseline named \"{0}\"")]
    UnknownName(String),
    /// A test image is not whole rows of pixels.
    #[error("the test image is not complete")]
    IncompleteImage,
    /// An edit setting of the case is wrong.
    #[error("an edit setting cannot be used: {0}")]
    Edit(#[from] EditError),
    /// The made-up sensor values are wrong.
    #[error("the sensor values cannot be used: {0}")]
    Sensor(#[from] SensorError),
    /// The calculation was abandoned.
    #[error("the image was not calculated: {0}")]
    Abandoned(#[from] Abandoned),
    /// The sensor stage did not do what the case asks.
    #[error("the sensor stage gave a warning: {0}")]
    Warning(String),
    /// The image could not be exported.
    #[error("the image could not be exported: {0}")]
    Export(#[from] ExportError),
    /// The exported file is not as expected.
    #[error("the exported file could not be read: {0}")]
    ExportedFile(&'static str),
    /// A file could not be read or written.
    #[error("a file could not be read or written: {0}")]
    File(#[from] std::io::Error),
    /// The baseline's file is damaged.
    #[error("the baseline's file is damaged")]
    Damaged,
    /// The new output is of another size or kind.
    #[error("the new output and the baseline differ in size or kind, so they cannot be compared")]
    OtherShape,
    /// An output is too small for MS-SSIM.
    #[error("no side may be shorter than 176 pixels")]
    TooSmall,
    /// The change is within its threshold.
    #[error("this change is not flagged, so there is nothing to settle")]
    NotFlagged,
    /// What would be accepted is not what the last review showed.
    #[error(
        "the last review did not show this change as it is now. Run `cargo xtask review-baselines`, and ask the \
         person again"
    )]
    NotShown,
    /// There is no number to raise the threshold to.
    #[error(
        "the threshold cannot be raised, since the difference is not a number or there is nothing to compare \
         with. Ask the person for another outcome"
    )]
    NoDifference,
    /// The new output would be flagged even against itself.
    #[error("the new output cannot be a baseline, since it cannot be compared even with itself")]
    NotComparable,
    /// Baselines and thresholds come from one system only.
    #[error(
        "a change can be accepted only on macOS on Apple silicon, where the baselines come from"
    )]
    OtherSystem,
    /// The list of thresholds does not suit the cases.
    #[error("the list of thresholds is wrong: {0}")]
    Thresholds(String),
}
