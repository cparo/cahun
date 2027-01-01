//! Fujifilm's RAF container: a header that points to an embedded preview (JPEG), a directory in a
//! format of Fujifilm's own, and the sensor values, which have a TIFF directory of their own.

use std::ops::Range;

use editor_core::metadata::{Metadata, Name, Place, Value};
use editor_core::sensor::{SensorValues, Turn};

use crate::error::RawError;
use crate::reader::{ByteOrder, Reader, data, text_or_data};
use crate::{jpeg, sensor, tags, tiff};

/// The bytes every RAF file starts with.
pub const MAGIC: &[u8] = b"FUJIFILMCCD-RAW ";

/// Where the header's list of parts starts: each a position and a length of four bytes.
const PARTS_AT: usize = 0x54;

/// Where the header names the camera model.
const MODEL_AT: usize = 0x1c;
/// The tag of the field that says how the camera was held.
const ORIENTATION: u16 = 0x0112;

/// The bytes set aside for the camera model, which ends in zeros.
const MODEL_LENGTH: usize = 32;

/// Reads all the metadata of the RAF file whose whole content is `file`.
pub fn read_metadata(file: &[u8]) -> Result<Metadata, RawError> {
    if !file.starts_with(MAGIC) {
        return Err(RawError::NotSupported);
    }
    let mut reader = Reader::new(file);
    reader.claim(0..MAGIC.len())?;
    read_header(&mut reader)?;
    let preview = part(&mut reader, 0, "the embedded preview")?;
    let directory = part(&mut reader, 1, "the raw file's directory")?;
    let sensor = part(&mut reader, 2, "the block of sensor values")?;
    if !preview.is_empty() {
        jpeg::read(&mut reader, preview, Place::EmbeddedPreview, 0)?;
    }
    if !directory.is_empty() {
        read_directory(&mut reader, &directory)?;
    }
    tiff::read(&mut reader, sensor, Place::SensorValues, 0)?;
    reader.finish()
}

/// Reads the sensor values of the RAF file whose whole content is `file`. Damage to
/// metadata that they do not need does not matter here.
pub fn read_sensor_values(file: &[u8]) -> Result<SensorValues, RawError> {
    if !file.starts_with(MAGIC) {
        return Err(RawError::NotSupported);
    }
    let mut reader = Reader::new(file);
    let compression = read_header(&mut reader)?;
    let model = reader.range(&reader.whole(), MODEL_AT, MODEL_LENGTH, "the header")?;
    let model = reader.peek(model).split(|byte| *byte == 0).next();
    if model != Some(sensor::MODEL) {
        return Err(RawError::CameraNotSupported);
    }
    if compression != 0 {
        return Err(RawError::Compressed);
    }
    let directory = part(&mut reader, 1, "the raw file's directory")?;
    let block = part(&mut reader, 2, "the block of sensor values")?;
    read_directory(&mut reader, &directory)?;
    tiff::read(&mut reader, block.clone(), Place::SensorValues, 0)?;
    let turn = read_turn(file, part(&mut reader, 0, "the embedded preview")?)?;
    sensor::read(&reader, &block, turn)
}

/// How to turn the photo upright, which only the embedded preview that fills `preview` records.
/// Without an orientation the photo is taken to be upright.
fn read_turn(file: &[u8], preview: Range<usize>) -> Result<Turn, RawError> {
    if preview.is_empty() {
        return Ok(Turn::None);
    }
    let position = preview.start;
    let mut reader = Reader::new(file);
    let result = jpeg::read(&mut reader, preview, Place::EmbeddedPreview, 0);
    let name = tags::Table::Image.name(ORIENTATION);
    let orientation = reader.fields().iter().find(|field| {
        field.place == Place::EmbeddedPreview
            && matches!(field.name, Name::Known(known) if Some(known) == name)
    });
    let Some(orientation) = orientation else {
        // Damage may be what hides it.
        return result.map(|()| Turn::None);
    };
    // The meaning of the codes is from the Exif standard.
    match &orientation.value {
        Value::Integers(codes) => match codes[..] {
            [1] => Ok(Turn::None),
            [3] => Ok(Turn::Half),
            [6] => Ok(Turn::Clockwise),
            [8] => Ok(Turn::Counterclockwise),
            [2 | 4 | 5 | 7] => Err(RawError::Mirrored),
            _ => Err(RawError::damaged("its orientation is unknown", position)),
        },
        _ => Err(RawError::damaged(
            "its orientation is not a number",
            position,
        )),
    }
}

/// Reads the fields at fixed positions in the header. Its other bytes are left unclaimed, so any
/// that are not zero are reported. Returns the compression code, which is zero for none.
fn read_header(reader: &mut Reader<'_>) -> Result<u64, RawError> {
    for (at, length, name) in [
        (0x10, 4, None),
        (0x14, 8, None),
        (MODEL_AT, MODEL_LENGTH, Some("Camera model")),
        (0x3c, 4, Some("Firmware version")),
    ] {
        let range = reader.range(&reader.whole(), at, length, "the header")?;
        let bytes = reader.claim(range)?;
        reader.reserve_field(length, at)?;
        reader.add(
            Place::RawFile,
            name.map_or_else(
                || Name::Unknown(format!("header bytes from {at}")),
                Name::Known,
            ),
            text_or_data(bytes),
        );
    }
    let range = reader.range(&reader.whole(), 0x6c, 4, "the header")?;
    let compression = ByteOrder::Big.unsigned(reader.claim(range)?);
    reader.add(
        Place::RawFile,
        Name::Known("Raw compression code"),
        Value::Integers(vec![compression as i64]),
    );
    Ok(compression)
}

/// The part of the file that entry `index` of the header's list points to.
fn part(reader: &mut Reader<'_>, index: usize, what: &str) -> Result<Range<usize>, RawError> {
    let entry = reader.range(&reader.whole(), PARTS_AT + 8 * index, 8, "the header")?;
    let entry = reader.claim(entry)?;
    let offset = ByteOrder::Big.unsigned(&entry[..4]) as usize;
    let length = ByteOrder::Big.unsigned(&entry[4..]) as usize;
    reader.range(&reader.whole(), offset, length, what)
}

/// Reads Fujifilm's directory: a count, then for each field its tag, length and bytes.
fn read_directory(reader: &mut Reader<'_>, window: &Range<usize>) -> Result<(), RawError> {
    let what = "the raw file's directory";
    let count = reader.range(window, 0, 4, what)?;
    let count = ByteOrder::Big.unsigned(reader.claim(count)?);
    let mut offset = 4;
    // A wrong count cannot loop for long: each round claims four bytes or fails.
    for _ in 0..count {
        let head = reader.range(window, offset, 4, what)?;
        let position = head.start;
        let head = reader.claim(head)?;
        let tag = ByteOrder::Big.unsigned(&head[..2]) as u16;
        let length = ByteOrder::Big.unsigned(&head[2..]) as usize;
        let range = reader.range(window, offset + 4, length, "a field of the raw file")?;
        reader.reserve_field(4 + length, position)?;
        let bytes = reader.claim(range)?;
        reader.add(
            Place::RawFile,
            tags::name_or_unknown(tags::raf(tag), tag),
            directory_value(tag, bytes),
        );
        offset += 4 + length;
    }
    Ok(())
}

/// The value of a directory field, whose type the file does not state.
fn directory_value(tag: u16, bytes: &[u8]) -> Value {
    let numbers = || {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| ByteOrder::Big.signed(pair))
    };
    match tag {
        // Dynamic range push.
        0x9650 if bytes.len() == 4 => {
            let pair: Vec<i64> = numbers().collect();
            Value::Fractions(vec![(pair[0], pair[1])])
        }
        // Sizes, positions and white balance levels.
        0x0100..=0x0121 | 0x2000..=0x2ff0 if bytes.len().is_multiple_of(2) => {
            Value::Integers(numbers().collect())
        }
        _ => data(bytes),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::test_file::{self, Entry};

    /// The value of the first field with this place and known name.
    fn known<'a>(metadata: &'a Metadata, place: Place, name: &'static str) -> Option<&'a Value> {
        metadata
            .fields
            .iter()
            .find(|f| f.place == place && f.name == Name::Known(name))
            .map(|f| &f.value)
    }

    /// The value of the first field with this place and unknown label.
    fn unknown<'a>(metadata: &'a Metadata, place: Place, label: &str) -> Option<&'a Value> {
        metadata
            .fields
            .iter()
            .find(|f| f.place == place && f.name == Name::Unknown(label.to_owned()))
            .map(|f| &f.value)
    }

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    #[test]
    fn test_read_metadata_finds_fields_in_every_place() -> Result<(), Box<dyn Error>> {
        let metadata = read_metadata(&test_file::raf())?;
        let model = known(&metadata, Place::RawFile, "Camera model");
        assert_eq!(model, Some(&text("X-E3")));
        let size = known(
            &metadata,
            Place::RawFile,
            "Full sensor size (height, width)",
        );
        assert_eq!(size, Some(&Value::Integers(vec![4, 6])));
        let push = known(
            &metadata,
            Place::RawFile,
            "Dynamic range push (stops, negated)",
        );
        assert_eq!(push, Some(&Value::Fractions(vec![(-172, 100)])));
        let artist = known(&metadata, Place::EmbeddedPreview, "Photographer");
        assert_eq!(artist, Some(&text("A. Tester")));
        let time = known(&metadata, Place::EmbeddedPreview, "Exposure time (s)");
        assert_eq!(time, Some(&Value::Fractions(vec![(10, 1000)])));
        let latitude = known(&metadata, Place::EmbeddedPreview, "GPS latitude");
        let degrees = vec![(1, 1), (2, 1), (3, 1)];
        assert_eq!(latitude, Some(&Value::Fractions(degrees)));
        let comment = known(&metadata, Place::EmbeddedPreview, "Comment");
        assert_eq!(comment, Some(&text("a comment")));
        let serial = known(&metadata, Place::MakerFields, "Internal serial number");
        assert_eq!(serial, Some(&text("FC B5430000")));
        let comment = known(&metadata, Place::EmbeddedThumbnail, "Comment");
        assert_eq!(comment, Some(&text("in the thumbnail")));
        let bits = known(&metadata, Place::SensorValues, "Bits per sensor value");
        assert_eq!(bits, Some(&Value::Integers(vec![14])));
        Ok(())
    }

    #[test]
    fn test_read_metadata_lists_what_it_does_not_understand() -> Result<(), Box<dyn Error>> {
        let metadata = read_metadata(&test_file::raf())?;
        for (place, label) in [
            (Place::RawFile, "tag 0xc000"),
            (Place::EmbeddedPreview, "tag 0xeeee"),
            (Place::EmbeddedPreview, "JPEG segment 0xe2"),
            (Place::MakerFields, "tag 0x1042"),
            (Place::SensorValues, "tag 0xf004"),
        ] {
            assert!(unknown(&metadata, place, label).is_some(), "{label}");
        }
        Ok(())
    }

    #[test]
    fn test_read_metadata_reports_bytes_outside_any_field() -> Result<(), Box<dyn Error>> {
        let mut file = test_file::raf();
        assert!(
            read_metadata(&file)?
                .fields
                .iter()
                .all(|f| f.place != Place::Unaccounted)
        );
        let end = file.len();
        file.extend(b"\0hidden");
        let metadata = read_metadata(&file)?;
        let label = format!("bytes from {}", end + 1);
        let hidden = unknown(&metadata, Place::Unaccounted, &label);
        assert_eq!(hidden, Some(&data(b"hidden")));
        Ok(())
    }

    #[test]
    fn test_read_metadata_rejects_every_truncated_file() {
        let file = test_file::raf();
        for length in 0..file.len() {
            assert!(read_metadata(&file[..length]).is_err(), "{length} bytes");
        }
    }

    #[test]
    fn test_read_metadata_survives_any_changed_byte() {
        let original = test_file::raf();
        for at in 0..original.len() {
            for value in [0x00, 0x01, 0x7f, 0x80, 0xff, original[at] ^ 0x04] {
                let mut file = original.clone();
                file[at] = value;
                // Either result is right; a panic or endless loop is not.
                let _ = read_metadata(&file);
            }
        }
    }

    #[test]
    fn test_read_metadata_rejects_a_directory_that_links_to_itself() {
        let tiff = test_file::tiff(&[Entry::short(0x0112, 1)], 8, &[]);
        let file = test_file::raf_with_preview(&test_file::jpeg(&tiff, &[]));
        let result = read_metadata(&file);
        assert!(
            matches!(&result, Err(RawError::Damaged { problem, .. }) if problem.contains("loop")),
            "{result:?}"
        );
    }

    #[test]
    fn test_read_metadata_limits_fields_that_share_bytes() {
        // Each of 5000 fields claims the same 60,000 bytes.
        let entries: Vec<Entry> = (0..5000)
            .map(|_| Entry::raw(0xeeee, 7, 60_000, 0_u32.to_le_bytes()))
            .collect();
        let tiff = test_file::tiff(&entries, 0, &[]);
        let file = test_file::raf_with_preview(&test_file::jpeg(&tiff, &[]));
        assert!(matches!(
            read_metadata(&file),
            Err(RawError::Damaged { .. })
        ));
    }
}
