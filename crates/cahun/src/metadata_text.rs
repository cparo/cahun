//! Metadata as text for a person to read. Whatever is left out is said to be, so that a review is
//! not falsely reassuring.

use std::fmt::Write;

use editor_core::metadata::{Metadata, Name, Value};

/// The most numbers shown of one field.
const MAX_NUMBERS: usize = 64;
/// The most bytes of data shown of one field, before the text found in it.
const MAX_BYTES: usize = 32;
/// The fewest characters in a row that count as text found in data.
const MIN_TEXT: usize = 4;

/// All the fields, under a heading for each place, then a summary.
pub fn format(metadata: &Metadata) -> String {
    let mut out = String::new();
    let mut unknown = 0;
    let mut places = Vec::new();
    for field in &metadata.fields {
        if !places.contains(&field.place) {
            places.push(field.place);
        }
    }
    for place in places {
        push(&mut out, format_args!("{place}\n"));
        for field in metadata.fields.iter().filter(|f| f.place == place) {
            match &field.name {
                Name::Known(name) => push(&mut out, format_args!("  {name}: ")),
                Name::Unknown(label) => {
                    unknown += 1;
                    push(&mut out, format_args!("  Unknown, {label}: "));
                }
            }
            out.push_str(&format_value(&field.value));
            out.push('\n');
        }
        out.push('\n');
    }
    push(
        &mut out,
        format_args!(
            "{} fields, {unknown} of them unknown. What can be seen in the picture itself is not \
             listed.\n",
            metadata.fields.len()
        ),
    );
    out
}

/// Appends formatted text.
fn push(out: &mut String, text: std::fmt::Arguments<'_>) {
    // Writing to a string cannot fail.
    let _ = out.write_fmt(text);
}

/// One value, on one line.
fn format_value(value: &Value) -> String {
    match value {
        Value::Text(text) if text.trim_end_matches(is_padding).is_empty() => "(blank)".to_owned(),
        Value::Text(text) => quote(text.trim_end_matches(is_padding)),
        Value::Integers(numbers) => list(numbers, i64::to_string),
        Value::Decimals(numbers) => list(numbers, f64::to_string),
        Value::Fractions(fractions) => list(fractions, |(top, bottom)| match bottom {
            0 => format!("{top}/0"),
            1 => top.to_string(),
            _ => format!("{} ({top}/{bottom})", *top as f64 / *bottom as f64),
        }),
        Value::Data { bytes, length } => format_data(bytes, *length),
    }
}

/// Whether a character only fills the rest of a field. Cameras use spaces and zeros.
fn is_padding(character: char) -> bool {
    matches!(character, ' ' | '\0')
}

/// The first values, and how many more there are.
fn list<T>(values: &[T], format: impl Fn(&T) -> String) -> String {
    if values.is_empty() {
        return "(empty)".to_owned();
    }
    let mut out: Vec<String> = values.iter().take(MAX_NUMBERS).map(format).collect();
    if values.len() > MAX_NUMBERS {
        out.push(format!("and {} more", values.len() - MAX_NUMBERS));
    }
    out.join(", ")
}

/// Data as text if it is all text; otherwise its first bytes and any text found in it. `length` is
/// how much there is in the file, of which `bytes` may be only the start.
fn format_data(bytes: &[u8], length: usize) -> String {
    if length == 0 {
        return "(empty)".to_owned();
    }
    if bytes.len() == length {
        if bytes.iter().all(|byte| *byte == 0) {
            return format!("{length} bytes, all zero");
        }
        if let Ok(text) = std::str::from_utf8(bytes)
            && !text.chars().any(char::is_control)
        {
            return format_value(&Value::Text(text.to_owned()));
        }
    }
    let shown = &bytes[..bytes.len().min(MAX_BYTES)];
    let hex: Vec<String> = shown.iter().map(|byte| format!("{byte:02x}")).collect();
    let mut out = format!(
        "{} {}: {}",
        length,
        if length == 1 { "byte" } else { "bytes" },
        hex.join(" ")
    );
    if length > shown.len() {
        push(&mut out, format_args!(" and {} more", length - shown.len()));
    }
    let texts: Vec<String> = find_text(bytes).iter().map(|text| quote(text)).collect();
    if !texts.is_empty() {
        push(&mut out, format_args!("; text in it: {}", texts.join(", ")));
    }
    if bytes.len() < length {
        push(
            &mut out,
            format_args!(
                " (only the first {} bytes were searched for text)",
                bytes.len()
            ),
        );
    }
    out
}

/// The runs of text in `bytes`, with one byte for each character or with two.
fn find_text(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    for chunk in bytes.utf8_chunks() {
        found.extend(chunk.valid().split(char::is_control).map(str::to_owned));
    }
    // Two bytes for each character, in either order and from either an even or an odd start.
    for start in [0, 1] {
        let mut run = String::new();
        for pair in bytes.get(start..).unwrap_or_default().chunks(2) {
            match *pair {
                [character, 0] | [character] if !char::from(character).is_control() => {
                    run.push(char::from(character));
                }
                _ => found.push(std::mem::take(&mut run)),
            }
        }
        found.push(run);
    }
    found
        .iter()
        .map(|text| text.trim())
        .filter(|text| text.chars().count() >= MIN_TEXT)
        .map(str::to_owned)
        .collect()
}

/// `text` in quotes, with every character that could disturb the terminal or hide other text
/// written as an escape.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        let hidden = matches!(character,
            '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
        if character.is_control() || hidden || matches!(character, '"' | '\\') {
            out.extend(character.escape_default());
        } else {
            out.push(character);
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use editor_core::metadata::{Field, Place};

    use super::*;

    fn data(bytes: &[u8]) -> Value {
        Value::Data {
            bytes: bytes.to_vec(),
            length: bytes.len(),
        }
    }

    #[test]
    fn test_format_groups_by_place_and_counts_unknown_fields() {
        let field = |place, name| Field {
            place,
            name,
            value: Value::Integers(vec![1, 2]),
        };
        let metadata = Metadata {
            fields: vec![
                field(Place::RawFile, Name::Known("Size")),
                field(Place::RawFile, Name::Unknown("tag 0xc000".to_owned())),
                field(Place::MakerFields, Name::Known("Rating")),
                field(Place::RawFile, Name::Known("Crop")),
            ],
        };
        assert_eq!(
            format(&metadata),
            "Raw file\n  Size: 1, 2\n  Unknown, tag 0xc000: 1, 2\n  Crop: 1, 2\n\n\
             Camera maker's own fields\n  Rating: 1, 2\n\n\
             4 fields, 1 of them unknown. What can be seen in the picture itself is not listed.\n"
        );
    }

    #[test]
    fn test_format_value_shows_each_kind() {
        let fractions = Value::Fractions(vec![(10, 1000), (72, 1), (0, 0)]);
        assert_eq!(format_value(&fractions), "0.01 (10/1000), 72, 0/0");
        assert_eq!(format_value(&Value::Text("  \0 ".to_owned())), "(blank)");
        assert_eq!(format_value(&data(b"0230")), "\"0230\"");
        assert_eq!(format_value(&data(&[0, 0])), "2 bytes, all zero");
        assert_eq!(format_value(&data(&[1, 255])), "2 bytes: 01 ff");
    }

    #[test]
    fn test_format_value_says_what_it_leaves_out() {
        let numbers = Value::Integers(vec![0; MAX_NUMBERS + 5]);
        assert!(format_value(&numbers).ends_with(", and 5 more"));
        let long = Value::Data {
            bytes: vec![1; 40],
            length: 100,
        };
        let shown = format_value(&long);
        assert!(shown.contains("and 68 more"), "{shown}");
        assert!(shown.contains("only the first 40 bytes"), "{shown}");
    }

    #[test]
    fn test_format_value_finds_text_deep_in_data() {
        let mut bytes = vec![1; 100];
        bytes.extend("José Núñez".as_bytes());
        bytes.push(1);
        bytes.extend("Jane Doe".encode_utf16().flat_map(u16::to_le_bytes));
        let shown = format_value(&data(&bytes));
        assert!(shown.contains("\"José Núñez\""), "{shown}");
        assert!(shown.contains("\"Jane Doe\""), "{shown}");
        let big_endian: Vec<u8> = "Jane Doe"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        assert!(format_value(&data(&big_endian)).contains("\"Jane Doe"));
    }

    #[test]
    fn test_quote_escapes_what_could_deceive_the_reader() {
        assert_eq!(
            quote("a\u{1b}[2K\0\u{202e}b\"é"),
            "\"a\\u{1b}[2K\\u{0}\\u{202e}b\\\"é\""
        );
    }
}
