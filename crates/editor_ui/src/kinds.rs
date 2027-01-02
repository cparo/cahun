//! What each kind of edit is called, and which kinds the user can add. Both the strip and the controls need it.

use std::fmt;

use editor_core::compose::Compose;
use editor_core::edit::{Edit, EditKind};
use editor_core::exposure::Exposure;
use editor_core::sharpening::Sharpening;
use editor_core::tone_curve::ToneCurve;

/// What the sensor stage is called.
pub const SENSOR_STAGE: &str = "Sensor stage";

/// What this kind of edit is called.
pub fn name(kind: &EditKind) -> &'static str {
    match kind {
        EditKind::Exposure(_) => "Exposure",
        EditKind::ToneCurve(_) => "Tone curve",
        EditKind::Sharpening(_) => "Sharpening",
        EditKind::Compose(_) => "Compose",
    }
}

/// An edit that the user can add. Its text is its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewEdit {
    /// Exposure at 0.
    Exposure,
    /// A straight line, which changes nothing.
    ToneCurve,
    /// Sharpening with its default settings.
    Sharpening,
    /// The frame as shot.
    Compose,
}

impl NewEdit {
    /// Every one, in the order in which they are offered.
    pub const ALL: [Self; 4] = [
        Self::Exposure,
        Self::ToneCurve,
        Self::Sharpening,
        Self::Compose,
    ];

    /// The edit as it is added.
    pub fn edit(self) -> Edit {
        Edit::new(match self {
            Self::Exposure => EditKind::Exposure(Exposure::default()),
            Self::ToneCurve => EditKind::ToneCurve(ToneCurve::default()),
            Self::Sharpening => EditKind::Sharpening(Sharpening::default()),
            Self::Compose => EditKind::Compose(Compose::default()),
        })
    }
}

impl fmt::Display for NewEdit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(name(&self.edit().kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_is_enabled_and_named_as_offered() {
        for (new, expected) in
            NewEdit::ALL
                .into_iter()
                .zip(["Exposure", "Tone curve", "Sharpening", "Compose"])
        {
            assert!(new.edit().enabled);
            assert_eq!(new.to_string(), expected);
        }
    }
}
