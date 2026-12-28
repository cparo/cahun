//! What a file says about a photo, in types that do not depend on the file's format.

use std::fmt;

/// Everything recorded about one photo, in the order it was found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Metadata {
    /// The fields, including those Cahun does not understand. The same name may appear in more
    /// than one place, with different values.
    pub fields: Vec<Field>,
}

/// One recorded fact.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// Where in the file it was found.
    pub place: Place,
    /// What it means, if Cahun knows.
    pub name: Name,
    /// What was recorded.
    pub value: Value,
}

/// The part of a file that a field was found in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The raw file's own headers.
    RawFile,
    /// The headers that describe the sensor values.
    SensorValues,
    /// The preview image embedded in the raw file.
    EmbeddedPreview,
    /// The fields in the embedded preview that only the camera's maker defines.
    MakerFields,
    /// The small image embedded in the embedded preview.
    EmbeddedThumbnail,
    /// Bytes that no header accounts for.
    Unaccounted,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::RawFile => "Raw file",
            Self::SensorValues => "Sensor values",
            Self::EmbeddedPreview => "Embedded preview",
            Self::MakerFields => "Camera maker's own fields",
            Self::EmbeddedThumbnail => "Embedded thumbnail",
            Self::Unaccounted => "Data outside any field",
        })
    }
}

/// What a field means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Name {
    /// A field Cahun understands, by its display name.
    Known(&'static str),
    /// A field Cahun does not understand, with how the file identifies it.
    Unknown(String),
}

/// A recorded value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Text, without the zero bytes that ended it. It comes from the file unchecked, so it may hold
    /// control characters.
    Text(String),
    /// Whole numbers. Some are codes that only the camera's maker defines.
    Integers(Vec<i64>),
    /// Fractions as (numerator, denominator). A denominator may be zero.
    Fractions(Vec<(i64, i64)>),
    /// Floating-point numbers.
    Decimals(Vec<f64>),
    /// Anything else, as recorded.
    Data {
        /// The bytes, or only the first of them when there are very many.
        bytes: Vec<u8>,
        /// How many bytes the file holds.
        length: usize,
    },
}
