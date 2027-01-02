//! Directories of tagged fields as TIFF files have them. Exif metadata, the camera maker's own
//! fields, and the description of the sensor values all use them.

use std::ops::Range;

use editor_core::metadata::{Place, Value};

use crate::error::RawError;
use crate::jpeg;
use crate::reader::{ByteOrder, Reader, data, text_or_data};
use crate::tags::{self, Table};

/// How Fujifilm's own fields start. The position of their directory follows.
const FUJIFILM: &[u8] = b"FUJIFILM";

/// One set of directories whose positions count from the start of the same block.
struct Block {
    window: Range<usize>,
    order: ByteOrder,
    place: Place,
    depth: usize,
    /// The positions of the directories already read, to detect loops.
    seen: Vec<usize>,
}

/// Reads the block of directories that fills `window`, starting with its header.
pub fn read(
    reader: &mut Reader<'_>,
    window: Range<usize>,
    place: Place,
    depth: usize,
) -> Result<(), RawError> {
    let header = reader.range(&window, 0, 8, "the start of a block of metadata")?;
    let position = header.start;
    let header = reader.claim(header)?;
    let order = match &header[..4] {
        b"II*\0" => ByteOrder::Little,
        b"MM\0*" => ByteOrder::Big,
        _ => {
            return Err(RawError::damaged(
                "a block of metadata does not start as one should",
                position,
            ));
        }
    };
    let table = match place {
        Place::SensorValues => Table::Sensor,
        _ => Table::Image,
    };
    let mut block = Block {
        window,
        order,
        place,
        depth,
        seen: Vec::new(),
    };
    let mut next = order.unsigned(&header[4..]) as usize;
    while next != 0 {
        next = block.read_directory(reader, next, table)?;
        // Exif puts the thumbnail's fields in the second directory.
        if table == Table::Image && depth == 0 {
            block.place = Place::EmbeddedThumbnail;
        }
    }
    Ok(())
}

/// Reads Fujifilm's own fields, which fill `window` and count positions from its start.
fn read_maker_fields(
    reader: &mut Reader<'_>,
    window: Range<usize>,
    depth: usize,
) -> Result<(), RawError> {
    let header = reader.range(&window, 0, FUJIFILM.len() + 4, "the camera maker's fields")?;
    let header = reader.claim(header)?;
    // Always in this order, whatever the order of the block around them.
    let order = ByteOrder::Little;
    let mut block = Block {
        window,
        order,
        place: Place::MakerFields,
        depth,
        seen: Vec::new(),
    };
    let first = order.unsigned(&header[FUJIFILM.len()..]) as usize;
    block.read_directory(reader, first, Table::Maker)?;
    Ok(())
}

impl Block {
    /// Reads the directory at `offset` and those its fields point to. Returns the position of the
    /// directory that follows it, or zero.
    fn read_directory(
        &mut self,
        reader: &mut Reader<'_>,
        offset: usize,
        table: Table,
    ) -> Result<usize, RawError> {
        let what = "a directory of metadata";
        let count = reader.range(&self.window, offset, 2, what)?;
        let position = count.start;
        if self.seen.contains(&offset) {
            return Err(RawError::damaged(
                "its directories of metadata form a loop",
                position,
            ));
        }
        self.seen.push(offset);
        let count = self.order.unsigned(reader.claim(count)?) as usize;
        let entries = reader.range(&self.window, offset + 2, 12 * count, what)?;
        reader.reserve_field(2 + 12 * count, position)?;
        let entries_at = entries.start;
        let entries = reader.claim(entries)?;
        // The position and length of blocks of data that two fields describe together.
        let mut data_at = Vec::new();
        let mut data_lengths = Vec::new();
        for (index, entry) in entries.as_chunks::<12>().0.iter().enumerate() {
            let entry_at = entries_at + 12 * index;
            let tag = self.order.unsigned(&entry[..2]) as u16;
            let value = self.read_value(reader, tag, table, entry, entry_at)?;
            let Some(value) = value else { continue };
            match table.data_part(tag) {
                Some(tags::DataPart::Position) => data_at = positions(&value, entry_at)?,
                Some(tags::DataPart::Length) => data_lengths = positions(&value, entry_at)?,
                None => {}
            }
            reader.add(self.place, table.identifier(tag), table.name(tag), value);
        }
        for (at, length) in data_at.into_iter().zip(data_lengths) {
            let range = reader.range(&self.window, at, length, "embedded data")?;
            if table == Table::Sensor {
                reader.claim(range)?;
            } else if length > 0 {
                jpeg::read(reader, range, Place::EmbeddedThumbnail, self.depth + 1)?;
            }
        }
        // The camera maker's directory may end without this link.
        let next = match reader.range(&self.window, offset + 2 + 12 * count, 4, what) {
            Err(_) if table == Table::Maker => return Ok(0),
            next => next?,
        };
        Ok(self.order.unsigned(reader.claim(next)?) as usize)
    }

    /// Reads the value of one field, given its 12-byte `entry`. When the field only points to more
    /// fields, reads those and returns `None`.
    fn read_value(
        &mut self,
        reader: &mut Reader<'_>,
        tag: u16,
        table: Table,
        entry: &[u8],
        entry_at: usize,
    ) -> Result<Option<Value>, RawError> {
        let kind = self.order.unsigned(&entry[2..4]) as u16;
        let count = self.order.unsigned(&entry[4..8]) as usize;
        let Some(size) = type_size(kind) else {
            // Without a known type there is no telling how long the value is, or whether these
            // bytes are the value or its position.
            return Ok(Some(data(&entry[2..])));
        };
        let what = "a field of metadata";
        let length = count
            .checked_mul(size)
            .ok_or_else(|| RawError::damaged(format!("{what} is too long"), entry_at))?;
        let range = if length <= 4 {
            entry_at + 8..entry_at + 8 + length
        } else {
            let offset = self.order.unsigned(&entry[8..]) as usize;
            let range = reader.range(&self.window, offset, length, what)?;
            if table == Table::Exif
                && tag == tags::MAKER_FIELDS
                && reader.peek(range.clone()).starts_with(FUJIFILM)
            {
                read_maker_fields(reader, range, self.depth)?;
                return Ok(None);
            }
            reader.reserve_field(length, entry_at)?;
            reader.claim(range.clone())?;
            range
        };
        let value = decode(self.order, kind, size, reader.peek(range));
        if let Some(target) = table.directory(tag) {
            for offset in positions(&value, entry_at)? {
                self.read_directory(reader, offset, target)?;
            }
            return Ok(None);
        }
        Ok(Some(value))
    }
}

/// The bytes that one value of a TIFF type takes, if the type is known.
fn type_size(kind: u16) -> Option<usize> {
    match kind {
        1 | 2 | 6 | 7 => Some(1),
        3 | 8 => Some(2),
        4 | 9 | 11 | 13 => Some(4),
        5 | 10 | 12 => Some(8),
        _ => None,
    }
}

/// The values of TIFF type `kind`, each `size` bytes long, in `bytes`.
fn decode(order: ByteOrder, kind: u16, size: usize, bytes: &[u8]) -> Value {
    let number = |bytes: &[u8]| match kind {
        6 | 8 | 9 | 10 => order.signed(bytes),
        _ => order.unsigned(bytes) as i64,
    };
    let values = bytes.chunks_exact(size);
    match kind {
        2 => text_or_data(bytes),
        5 | 10 => Value::Fractions(
            values
                .map(|pair| (number(&pair[..4]), number(&pair[4..])))
                .collect(),
        ),
        11 => Value::Decimals(
            values
                .map(|bytes| f64::from(f32::from_bits(order.unsigned(bytes) as u32)))
                .collect(),
        ),
        12 => Value::Decimals(
            values
                .map(|bytes| f64::from_bits(order.unsigned(bytes)))
                .collect(),
        ),
        // A long run of single bytes is some other data, such as text in an unusual encoding.
        1 | 6 if bytes.len() > 4 => data(bytes),
        7 => data(bytes),
        _ => Value::Integers(values.map(number).collect()),
    }
}

/// A field's whole numbers as positions or lengths.
fn positions(value: &Value, entry_at: usize) -> Result<Vec<usize>, RawError> {
    let wrong = || RawError::damaged("a field that should hold a position does not", entry_at);
    let Value::Integers(numbers) = value else {
        return Err(wrong());
    };
    numbers
        .iter()
        .map(|number| usize::try_from(*number).map_err(|_| wrong()))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::metadata::Field;

    use super::*;
    use crate::test_file::{self, Entry};

    /// The name, or else the identifier, and the value of each field.
    fn read_image(tiff: &[u8]) -> Result<Vec<(String, Value)>, RawError> {
        let mut reader = Reader::new(tiff);
        read(&mut reader, 0..tiff.len(), Place::EmbeddedPreview, 0)?;
        let fields = reader.finish()?.fields;
        let label = |f: &Field| f.name.as_deref().unwrap_or(&f.identifier).to_owned();
        Ok(fields.into_iter().map(|f| (label(&f), f.value)).collect())
    }

    #[test]
    fn test_read_keeps_a_field_of_unknown_type() -> Result<(), Box<dyn Error>> {
        let entry = Entry::raw(0x010e, 99, 1, [1, 2, 3, 4]);
        let fields = read_image(&test_file::tiff(&[entry], 0, &[]))?;
        let expected = data(&[99, 0, 1, 0, 0, 0, 1, 2, 3, 4]);
        assert_eq!(fields, [("Image description".to_owned(), expected)]);
        Ok(())
    }

    #[test]
    fn test_read_accepts_big_endian() -> Result<(), Box<dyn Error>> {
        let tiff = b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let expected = Value::Integers(vec![6]);
        assert_eq!(
            read_image(tiff)?,
            [("Orientation code".to_owned(), expected)]
        );
        Ok(())
    }

    #[test]
    fn test_read_lists_maker_fields_of_other_makers() -> Result<(), Box<dyn Error>> {
        let mut entries = vec![Entry::raw(tags::MAKER_FIELDS, 7, 8, [0; 4])];
        entries[0].bytes = Some(b"SOMEONE!".to_vec());
        let exif = test_file::tiff_with_exif(&entries);
        let fields = read_image(&exif)?;
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].1, data(b"SOMEONE!"));
        Ok(())
    }

    #[test]
    fn test_decode_reads_each_type() {
        let little = ByteOrder::Little;
        assert_eq!(
            decode(little, 8, 2, &[0xff, 0xff]),
            Value::Integers(vec![-1])
        );
        assert_eq!(
            decode(little, 3, 2, &[0xff, 0xff]),
            Value::Integers(vec![65535])
        );
        assert_eq!(
            decode(little, 11, 4, &1.5_f32.to_le_bytes()),
            Value::Decimals(vec![1.5])
        );
        assert_eq!(
            decode(little, 12, 8, &2.5_f64.to_le_bytes()),
            Value::Decimals(vec![2.5])
        );
        assert_eq!(decode(little, 2, 1, b"a\0\0"), Value::Text("a".to_owned()));
        assert_eq!(decode(little, 2, 1, &[0xff, 0]), data(&[0xff, 0]));
    }
}
