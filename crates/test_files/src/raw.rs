//! Builds small made-up raw files for the tests, so that no real photo is needed.

/// What every one of Fujifilm's raw files starts with.
const MAGIC: &[u8] = b"FUJIFILMCCD-RAW ";

/// One field to put in a directory.
pub struct Entry {
    tag: u16,
    kind: u16,
    count: u32,
    /// The value itself, or its position.
    inline: [u8; 4],
    /// The value, when it is stored outside the directory.
    pub bytes: Option<Vec<u8>>,
}

impl Entry {
    /// A field with exactly these parts.
    pub fn raw(tag: u16, kind: u16, count: u32, inline: [u8; 4]) -> Self {
        Self {
            tag,
            kind,
            count,
            inline,
            bytes: None,
        }
    }

    /// A field holding one 16-bit number.
    pub fn short(tag: u16, value: u16) -> Self {
        let [low, high] = value.to_le_bytes();
        Self::raw(tag, 3, 1, [low, high, 0, 0])
    }

    /// A field holding one 32-bit number.
    pub fn long(tag: u16, value: usize) -> Self {
        Self::raw(tag, 4, 1, (value as u32).to_le_bytes())
    }

    /// A field of more than four bytes.
    fn stored(tag: u16, kind: u16, count: usize, bytes: &[u8]) -> Self {
        Self {
            bytes: Some(bytes.to_vec()),
            ..Self::raw(tag, kind, count as u32, [0; 4])
        }
    }

    /// A field holding several 32-bit numbers.
    fn longs(tag: u16, numbers: &[u32]) -> Self {
        let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
        Self::stored(tag, 4, numbers.len(), &bytes)
    }

    fn text(tag: u16, text: &str) -> Self {
        let bytes = [text.as_bytes(), b"\0"].concat();
        Self::stored(tag, 2, bytes.len(), &bytes)
    }

    fn fractions(tag: u16, numbers: &[u32]) -> Self {
        let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
        Self::stored(tag, 5, numbers.len() / 2, &bytes)
    }
}

/// The bytes that a directory of these entries takes, with its stored values.
fn directory_length(entries: &[Entry]) -> usize {
    let stored = entries.iter().filter_map(|e| e.bytes.as_ref());
    6 + 12 * entries.len() + stored.map(Vec::len).sum::<usize>()
}

/// A little-endian directory that will be placed `at` bytes into its block, then its stored values.
fn directory(at: usize, entries: &[Entry], next: usize) -> Vec<u8> {
    let mut out = (entries.len() as u16).to_le_bytes().to_vec();
    let mut stored: Vec<u8> = Vec::new();
    let stored_at = at + 6 + 12 * entries.len();
    for entry in entries {
        out.extend(entry.tag.to_le_bytes());
        out.extend(entry.kind.to_le_bytes());
        out.extend(entry.count.to_le_bytes());
        if let Some(bytes) = &entry.bytes {
            out.extend(((stored_at + stored.len()) as u32).to_le_bytes());
            stored.extend(bytes);
        } else {
            out.extend(entry.inline);
        }
    }
    out.extend((next as u32).to_le_bytes());
    out.extend(stored);
    out
}

/// A block with one directory that links to `next`, and `rest` after it.
pub fn tiff(entries: &[Entry], next: usize, rest: &[u8]) -> Vec<u8> {
    let mut out = b"II*\0\x08\0\0\0".to_vec();
    out.extend(directory(8, entries, next));
    out.extend(rest);
    out
}

/// A block whose only fields are these Exif ones.
pub fn tiff_with_exif(entries: &[Entry]) -> Vec<u8> {
    let exif_at = 8 + 18;
    let exif = directory(exif_at, entries, 0);
    tiff(&[Entry::long(0x8769, exif_at)], 0, &exif)
}

/// A JPEG segment.
fn segment(marker: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![0xff, marker];
    out.extend((content.len() as u16 + 2).to_be_bytes());
    out.extend(content);
    out
}

/// A JPEG image with this Exif block, which must fit one segment, and more segments.
pub fn jpeg(exif: &[u8], segments: &[u8]) -> Vec<u8> {
    let mut out = vec![0xff, 0xd8];
    if !exif.is_empty() {
        out.extend(segment(0xe1, &[b"Exif\0\0", exif].concat()));
    }
    out.extend(segments);
    out.extend(segment(0xda, &[1, 2, 3]));
    out.extend([9, 0xff, 0, 9, 0xff, 0xd9]);
    out
}

/// A preview with every kind of metadata a camera's preview can have.
fn preview() -> Vec<u8> {
    let maker_entries = [Entry::text(0x0010, "FC B5430000"), Entry::short(0x1042, 54)];
    let mut maker = b"FUJIFILM\x0c\0\0\0".to_vec();
    maker.extend(directory(12, &maker_entries, 0));

    let image_entries = |exif, gps| {
        [
            Entry::text(0x013b, "A. Tester"),
            Entry::long(0x8769, exif),
            Entry::long(0x8825, gps),
            Entry::short(0xeeee, 7),
        ]
    };
    let exif_entries = [
        Entry::fractions(0x829a, &[10, 1000]),
        Entry::stored(0x927c, 7, maker.len(), &maker),
    ];
    let gps_entries = [Entry::fractions(0x0002, &[1, 1, 2, 1, 3, 1])];
    let thumbnail = jpeg(&[], &segment(0xfe, b"in the thumbnail"));
    let thumbnail_entries = |at| {
        [
            Entry::long(0x0201, at),
            Entry::long(0x0202, thumbnail.len()),
        ]
    };

    let exif_at = 8 + directory_length(&image_entries(0, 0));
    let gps_at = exif_at + directory_length(&exif_entries);
    let second_at = gps_at + directory_length(&gps_entries);
    let thumbnail_at = second_at + directory_length(&thumbnail_entries(0));
    let rest = [
        directory(exif_at, &exif_entries, 0),
        directory(gps_at, &gps_entries, 0),
        directory(second_at, &thumbnail_entries(thumbnail_at), 0),
        thumbnail.clone(),
    ]
    .concat();
    let exif = tiff(&image_entries(exif_at, gps_at), second_at, &rest);
    let segments = [segment(0xe2, b"vendor"), segment(0xfe, b"a comment")].concat();
    jpeg(&exif, &segments)
}

/// The X-E3's color filter layout as its files list it, from the last pixel of the tile to the first.
const LAYOUT: [u8; 36] = [
    2, 1, 1, 0, 1, 1, //
    0, 1, 1, 2, 1, 1, //
    1, 2, 0, 1, 0, 2, //
    0, 1, 1, 2, 1, 1, //
    2, 1, 1, 0, 1, 1, //
    1, 0, 2, 1, 2, 0,
];

/// The value of the pixel `at` this place in [`raf`]'s sensor of 4 rows and 6 columns.
pub fn sensor_value(at: u16) -> u16 {
    1000 + 600 * at
}

/// A complete raw file with metadata in every place.
pub fn raf() -> Vec<u8> {
    raf_with_preview(&preview())
}

/// A complete raw file with this preview.
pub fn raf_with_preview(preview: &[u8]) -> Vec<u8> {
    let mut fields = 7_u32.to_be_bytes().to_vec();
    fields.extend([0x01, 0x00, 0, 4, 0, 4, 0, 6]);
    fields.extend([0x01, 0x10, 0, 4, 0, 1, 0, 2]);
    fields.extend([0x01, 0x11, 0, 4, 0, 3, 0, 4]);
    fields.extend([0x01, 0x15, 0, 4, 0, 9, 0, 16]);
    fields.extend([0x01, 0x31, 0, 36]);
    fields.extend(LAYOUT);
    fields.extend([0x96, 0x50, 0, 4, 0xff, 0x54, 0, 100]);
    fields.extend([0xc0, 0x00, 0, 3, 1, 2, 3]);

    let sensor_at = 8 + 18;
    let values: Vec<u8> = (0..24)
        .flat_map(|at| sensor_value(at).to_le_bytes())
        .collect();
    let sensor_entries = |at| {
        [
            Entry::long(0xf001, 6),
            Entry::long(0xf002, 4),
            Entry::long(0xf003, 14),
            Entry::long(0xf004, 1),
            Entry::long(0xf007, at),
            Entry::long(0xf008, values.len()),
            Entry::longs(0xf00a, &[1022; 36]),
            Entry::longs(0xf00e, &[302, 349, 1000]),
        ]
    };
    let values_at = sensor_at + directory_length(&sensor_entries(0));
    let mut rest = directory(sensor_at, &sensor_entries(values_at), 0);
    rest.extend(values);
    let sensor = tiff(&[Entry::long(0xf000, sensor_at)], 0, &rest);

    let mut out = MAGIC.to_vec();
    out.extend(b"0201AB000000");
    out.extend(b"X-E3");
    out.resize(0x3c, 0);
    out.extend(b"0130");
    out.resize(0x54, 0);
    let mut at = 0x94_u32;
    for part in [preview, &fields, &sensor] {
        out.extend(at.to_be_bytes());
        out.extend((part.len() as u32).to_be_bytes());
        at += part.len() as u32;
    }
    out.resize(0x94, 0);
    out.extend([preview, &fields, &sensor].concat());
    out
}
