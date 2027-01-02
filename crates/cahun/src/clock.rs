//! What time it is where the user is.

use editor_core::snapshot::LocalTime;
use jiff::ZonedDateTime;

/// What the system's clock and time zone say now. Without a time zone, this is in UTC.
///
/// That is so on Windows, where `jiff` needs a list of time zones that Cahun does not have (ADR-0088).
pub fn local_time() -> LocalTime {
    in_parts(&ZonedDateTime::now())
}

/// This time in parts, without fractions of a second.
fn in_parts(time: &ZonedDateTime) -> LocalTime {
    // All but the year are never negative.
    let part = |part: i8| part.unsigned_abs();
    LocalTime {
        year: u16::try_from(time.year()).unwrap_or_default(),
        month: part(time.month()),
        day: part(time.day()),
        hour: part(time.hour()),
        minute: part(time.minute()),
        second: part(time.second()),
        // Less than a day, and so small enough.
        offset: i16::try_from(time.offset().seconds() / 60).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use jiff::Timestamp;
    use jiff::tz::{Offset, TimeZone};

    use super::*;

    #[test]
    fn test_in_parts_keeps_the_local_time_and_its_offset() -> Result<(), Box<dyn Error>> {
        // A moment at the end of the year in UTC, which is another day elsewhere.
        let moment = Timestamp::from_second(1_798_761_599)?;
        for (seconds, clock, offset) in [
            (0, "2026-12-31 23:59:59", "+00:00"),
            (49_500, "2027-01-01 13:44:59", "+13:45"),
            (-12_600, "2026-12-31 20:29:59", "-03:30"),
        ] {
            let zone = TimeZone::fixed(Offset::from_seconds(seconds)?);
            let time = in_parts(&moment.to_zoned_datetime(zone));
            assert_eq!(
                (time.to_string().as_str(), time.offset_text().as_str()),
                (clock, offset)
            );
        }
        Ok(())
    }
}
