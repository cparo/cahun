//! What an edit setting may be.

use std::fmt;

use crate::error::EditError;

/// The range and default of an edit setting that is a number. Each is defined once, as a constant of the
/// edit it belongs to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberSetting {
    /// The lowest value allowed.
    pub min: f32,
    /// The highest value allowed.
    pub max: f32,
    /// The value of an edit that does not set another.
    pub default: f32,
}

impl NumberSetting {
    /// Gives back `value` if the setting may have it.
    ///
    /// # Errors
    ///
    /// When it is out of range, or not a number.
    pub fn check(&self, value: f32) -> Result<f32, EditError> {
        if (self.min..=self.max).contains(&value) {
            Ok(value)
        } else {
            Err(EditError::OutOfRange {
                value,
                allowed: *self,
            })
        }
    }
}

/// Says what is allowed, as in "a number from -5 to 5".
impl fmt::Display for NumberSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a number from {} to {}", self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTING: NumberSetting = NumberSetting {
        min: -0.5,
        max: 2.0,
        default: 1.0,
    };

    #[test]
    fn test_check_accepts_only_the_range() {
        for value in [-0.5, 0.0, 2.0] {
            assert_eq!(SETTING.check(value), Ok(value));
        }
        for value in [-0.501, 2.001, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            assert!(SETTING.check(value).is_err(), "{value}");
        }
    }

    #[test]
    fn test_display_says_what_is_allowed() {
        assert_eq!(SETTING.to_string(), "a number from -0.5 to 2");
    }
}
