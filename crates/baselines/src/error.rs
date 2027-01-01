//! Why a baseline could not be compared.

use editor_core::{EditError, SensorError};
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
    /// The list of thresholds does not suit the cases.
    #[error("the list of thresholds is wrong: {0}")]
    Thresholds(String),
}
