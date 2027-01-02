//! The metadata of a JPEG image embedded in a raw file. The picture itself is not decoded.

use std::ops::Range;

use editor_core::metadata::Place;

use crate::error::RawError;
use crate::reader::{ByteOrder, Reader, data, text_or_data};
use crate::tiff;

/// How an Exif segment starts.
const EXIF: &[u8] = b"Exif\0\0";
/// How an XMP segment starts.
const XMP: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
/// How deep images may be embedded in each other. A camera's preview holds one thumbnail.
const MAX_DEPTH: usize = 3;

/// Reads the JPEG image that starts at the start of `window`. Bytes after its end are left
/// unclaimed.
pub fn read(
    reader: &mut Reader<'_>,
    window: Range<usize>,
    place: Place,
    depth: usize,
) -> Result<(), RawError> {
    let position = window.start;
    if depth >= MAX_DEPTH {
        return Err(RawError::damaged(
            "images are embedded in each other too deeply",
            position,
        ));
    }
    let start = reader.range(&window, 0, 2, "an embedded image")?;
    if reader.claim(start)? != [0xff, 0xd8] {
        return Err(RawError::damaged(
            "an embedded image is not a JPEG",
            position,
        ));
    }
    let mut offset = 2;
    loop {
        let head = reader.range(&window, offset, 2, "an embedded image")?;
        let position = head.start;
        let marker = match *reader.peek(head.clone()) {
            // Any number of 0xff bytes may come before a marker.
            [0xff, 0xff] => {
                reader.claim(position..position + 1)?;
                offset += 1;
                continue;
            }
            [0xff, marker] => marker,
            _ => {
                return Err(RawError::damaged(
                    "an embedded image has no marker where one belongs",
                    position,
                ));
            }
        };
        reader.claim(head)?;
        offset += 2;
        match marker {
            // The end of the image.
            0xd9 => return Ok(()),
            // Markers with nothing after them.
            0x01 | 0xd0..=0xd7 => continue,
            _ => {}
        }
        let what = "a segment of an embedded image";
        let size = reader.range(&window, offset, 2, what)?;
        // The length includes its own two bytes.
        let length = ByteOrder::Big.unsigned(reader.claim(size)?) as usize;
        let content = length
            .checked_sub(2)
            .ok_or_else(|| RawError::damaged(format!("{what} has no length"), position))?;
        let content = reader.range(&window, offset + 2, content, what)?;
        offset += length;
        read_segment(reader, marker, content, place, depth)?;
        if marker == 0xda {
            let picture = reader.range(&window, offset, 0, what)?.start..window.end;
            let length = picture_length(reader.peek(picture.clone()));
            reader.claim(picture.start..picture.start + length)?;
            offset += length;
        }
    }
}

/// Reads one segment, whose content is `content`.
fn read_segment(
    reader: &mut Reader<'_>,
    marker: u8,
    content: Range<usize>,
    place: Place,
    depth: usize,
) -> Result<(), RawError> {
    let bytes = reader.peek(content.clone());
    if marker == 0xe1 && bytes.starts_with(EXIF) {
        let directories = content.start + EXIF.len()..content.end;
        reader.claim(content.start..directories.start)?;
        return tiff::read(reader, directories, place, depth);
    }
    reader.claim(content.clone())?;
    // The tables and sizes needed to decode the picture.
    if matches!(marker, 0xc0..=0xcf | 0xda..=0xdd) {
        return Ok(());
    }
    reader.reserve_field(4 + bytes.len(), content.start)?;
    let segment = format!("JPEG segment {marker:#04x}");
    let (identifier, name, value) = match marker {
        0xfe => (segment, Some("Comment"), text_or_data(bytes)),
        0xe1 if bytes.starts_with(XMP) => (
            format!("{segment} XMP"),
            Some("XMP description"),
            text_or_data(&bytes[XMP.len()..]),
        ),
        _ => (segment, None, data(bytes)),
    };
    reader.add(place, identifier, name, value);
    Ok(())
}

/// How many bytes of compressed picture come before the next marker.
fn picture_length(bytes: &[u8]) -> usize {
    bytes
        .windows(2)
        // In the picture, 0xff is followed by a zero, or by a restart marker.
        .position(|pair| pair[0] == 0xff && !matches!(pair[1], 0x00 | 0xd0..=0xd7))
        .unwrap_or(bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_picture_length_skips_stuffed_and_restart_bytes() {
        assert_eq!(
            picture_length(&[1, 0xff, 0, 2, 0xff, 0xd3, 3, 0xff, 0xd9]),
            7
        );
        assert_eq!(picture_length(&[1, 0xff, 0]), 3);
    }

    #[test]
    fn test_read_limits_depth() {
        let image = [0xff, 0xd8, 0xff, 0xd9];
        let mut reader = Reader::new(&image);
        assert!(read(&mut reader, 0..4, Place::EmbeddedThumbnail, 0).is_ok());
        assert!(read(&mut reader, 0..4, Place::EmbeddedThumbnail, MAX_DEPTH).is_err());
    }
}
