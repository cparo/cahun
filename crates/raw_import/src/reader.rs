//! Bounds-checked access to a file held in memory. Every part that is read is claimed, so that what
//! is left at the end can be reported instead of missed.

use std::borrow::Cow;
use std::ops::Range;

use editor_core::metadata::{Field, Metadata, Place, Value};

use crate::error::RawError;

/// The most bytes of fields to keep, not counting those that no header accounts for. Real files hold well
/// under 1 MB. A damaged or hostile file can
/// point many fields at the same bytes, which would otherwise use unlimited memory.
const MAX_FIELD_BYTES: usize = 8 << 20;

/// The order of the bytes in a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    /// Least significant byte first.
    Little,
    /// Most significant byte first.
    Big,
}

impl ByteOrder {
    /// The unsigned number in `bytes`, of which there are at most eight.
    pub fn unsigned(self, bytes: &[u8]) -> u64 {
        let add = |number: u64, byte: &u8| (number << 8) | u64::from(*byte);
        match self {
            Self::Little => bytes.iter().rev().fold(0, add),
            Self::Big => bytes.iter().fold(0, add),
        }
    }

    /// The signed (two's complement) number in `bytes`, of which there are one to four.
    pub fn signed(self, bytes: &[u8]) -> i64 {
        let unsigned = self.unsigned(bytes) as i64;
        let range = 1_i64 << (8 * bytes.len());
        if unsigned >= range / 2 {
            unsigned - range
        } else {
            unsigned
        }
    }
}

/// Reads one file and collects its metadata.
pub struct Reader<'a> {
    data: &'a [u8],
    claimed: Vec<Range<usize>>,
    claimed_bytes: usize,
    field_bytes: usize,
    fields: Vec<Field>,
}

impl<'a> Reader<'a> {
    /// A reader of the file whose whole content is `data`.
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            claimed: Vec::new(),
            claimed_bytes: 0,
            field_bytes: 0,
            fields: Vec::new(),
        }
    }

    /// The whole file.
    pub fn whole(&self) -> Range<usize> {
        0..self.data.len()
    }

    /// The `length` bytes that start `offset` bytes into `window`, as a range of the file.
    /// `what` names them in the error when they do not fit.
    pub fn range(
        &self,
        window: &Range<usize>,
        offset: usize,
        length: usize,
        what: &str,
    ) -> Result<Range<usize>, RawError> {
        window
            .start
            .checked_add(offset)
            .and_then(|start| Some(start..start.checked_add(length)?))
            .filter(|range| range.end <= window.end && range.end <= self.data.len())
            .ok_or_else(|| {
                RawError::damaged(
                    format!("{what} runs past the end of the data that holds it"),
                    window.start.saturating_add(offset),
                )
            })
    }

    /// The bytes of `range`, without claiming them. Empty if the range is not in the file.
    pub fn peek(&self, range: Range<usize>) -> &'a [u8] {
        self.data.get(range).unwrap_or_default()
    }

    /// The bytes of `range`, which are now accounted for.
    pub fn claim(&mut self, range: Range<usize>) -> Result<&'a [u8], RawError> {
        // Real files hardly reuse any bytes. The limit stops nested structures that point back at
        // the same bytes from multiplying the work.
        self.claimed_bytes = self.claimed_bytes.saturating_add(range.len());
        if self.claimed_bytes > self.data.len().saturating_mul(2) {
            return Err(RawError::damaged(
                "its parts overlap each other",
                range.start,
            ));
        }
        let bytes = self.peek(range.clone());
        self.claimed.push(range);
        Ok(bytes)
    }

    /// Checks that a field of `length` bytes stays within the limit on all fields together. Called
    /// before the field is copied.
    pub fn reserve_field(&mut self, length: usize, position: usize) -> Result<(), RawError> {
        self.field_bytes = self.field_bytes.saturating_add(length);
        if self.field_bytes > MAX_FIELD_BYTES {
            return Err(RawError::damaged("it has too much metadata", position));
        }
        Ok(())
    }

    /// Adds a field with this identifier, and its name if it is understood. The caller has already called
    /// [`Reader::reserve_field`].
    pub fn add(
        &mut self,
        place: Place,
        identifier: impl Into<String>,
        name: Option<&'static str>,
        value: Value,
    ) {
        self.fields.push(Field {
            place,
            identifier: identifier.into(),
            name: name.map(Cow::Borrowed),
            value,
        });
    }

    /// The fields read so far.
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Ends the reading: adds every run of bytes that was not claimed, except for zeros, and returns
    /// all the fields.
    pub fn finish(mut self) -> Result<Metadata, RawError> {
        let mut claimed = std::mem::take(&mut self.claimed);
        claimed.sort_by_key(|range| range.start);
        let end = self.data.len();
        claimed.push(end..end);
        let mut position = 0;
        for range in claimed {
            if range.start > position {
                self.add_unaccounted(position..range.start);
            }
            position = position.max(range.end);
        }
        Ok(Metadata {
            fields: self.fields,
        })
    }

    /// Adds the bytes of `gap` as an unknown field, without the zeros at either end.
    fn add_unaccounted(&mut self, gap: Range<usize>) {
        let bytes = self.peek(gap.clone());
        let Some(first) = bytes.iter().position(|byte| *byte != 0) else {
            return;
        };
        let last = bytes.iter().rposition(|byte| *byte != 0).unwrap_or(first);
        // Not limited: every byte of the file is in one gap at most.
        self.add(
            Place::Unaccounted,
            format!("bytes from {}", gap.start + first),
            None,
            data(&bytes[first..=last]),
        );
    }
}

/// `bytes` as text if they are valid text once the zeros that end them are removed, or as data.
pub fn text_or_data(bytes: &[u8]) -> Value {
    let end = bytes
        .iter()
        .rposition(|b| *b != 0)
        .map_or(0, |last| last + 1);
    match std::str::from_utf8(&bytes[..end]) {
        Ok(text) => Value::Text(text.to_owned()),
        Err(_) => data(bytes),
    }
}

/// `bytes` as data.
pub fn data(bytes: &[u8]) -> Value {
    Value::Data(bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_signed_reads_negative_numbers_in_both_orders() {
        assert_eq!(ByteOrder::Big.signed(&[0xff, 0x54]), -172);
        assert_eq!(ByteOrder::Little.signed(&[0x54, 0xff]), -172);
        assert_eq!(
            ByteOrder::Little.signed(&[0xff, 0xff, 0xff, 0x7f]),
            0x7fff_ffff
        );
    }

    #[test]
    fn test_range_rejects_overflow_and_overrun() {
        let reader = Reader::new(&[0; 8]);
        assert!(reader.range(&(2..6), 0, 4, "x").is_ok());
        assert!(reader.range(&(2..6), 1, 4, "x").is_err());
        assert!(reader.range(&(2..6), usize::MAX, 1, "x").is_err());
        assert!(reader.range(&(2..6), 0, usize::MAX, "x").is_err());
    }

    #[test]
    fn test_finish_reports_unclaimed_bytes_without_zeros() -> Result<(), Box<dyn Error>> {
        let mut reader = Reader::new(&[1, 1, 0, 7, 0, 8, 0, 1, 0, 0]);
        reader.claim(7..8)?;
        reader.claim(0..2)?;
        let fields = reader.finish()?.fields;
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].identifier, "bytes from 3");
        assert_eq!(fields[0].name, None);
        assert_eq!(fields[0].value, data(&[7, 0, 8]));
        Ok(())
    }

    #[test]
    fn test_finish_keeps_long_runs_whole() -> Result<(), Box<dyn Error>> {
        let bytes = vec![7; MAX_FIELD_BYTES + 1];
        let fields = Reader::new(&bytes).finish()?.fields;
        assert_eq!(fields.len(), 1);
        assert!(fields[0].value == data(&bytes));
        Ok(())
    }

    #[test]
    fn test_claim_limits_repeated_reading() -> Result<(), Box<dyn Error>> {
        let mut reader = Reader::new(&[0; 4]);
        reader.claim(0..4)?;
        reader.claim(0..4)?;
        assert!(reader.claim(0..1).is_err());
        Ok(())
    }

    #[test]
    fn test_reserve_field_limits_the_total() {
        let mut reader = Reader::new(&[]);
        assert!(reader.reserve_field(MAX_FIELD_BYTES, 0).is_ok());
        assert!(reader.reserve_field(1, 0).is_err());
    }
}
