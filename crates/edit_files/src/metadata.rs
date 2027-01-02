//! The metadata of a photo, whole: the entry `metadata.toml` of a project.
//!
//! It can say where the photo was taken and by whom, so no error repeats any of it.

use std::borrow::Cow;

use editor_core::metadata::{Field, Metadata, Place, Value};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::error::ProjectError;
use crate::text::{count_separators, list, long_number, string};

/// The most bytes of this entry, to keep memory use bounded. That of an X-E3 photo has about 0.1 MB.
pub const MAX_BYTES: u64 = 64 << 20;

/// The most separators in this entry, which limit the memory that reading it takes.
const MAX_SEPARATORS: usize = 1_000_000;

/// What the error says when there is more than that.
pub const TOO_MUCH: &str = "the photo has more metadata than a project may hold";

/// Every place, by its name in a project. These names must not change, unlike those shown to the user.
const PLACES: [(&str, Place); 6] = [
    ("raw file", Place::RawFile),
    ("sensor values", Place::SensorValues),
    ("embedded preview", Place::EmbeddedPreview),
    ("maker fields", Place::MakerFields),
    ("embedded thumbnail", Place::EmbeddedThumbnail),
    ("unaccounted", Place::Unaccounted),
];

/// The names of the values, of which each field has one.
const VALUES: [&str; 5] = ["text", "integers", "fractions", "decimals", "data"];

/// The entry for this metadata.
///
/// # Errors
///
/// When there is too much of it.
pub fn write_metadata(metadata: &Metadata) -> Result<String, ProjectError> {
    let mut out = String::new();
    for field in &metadata.fields {
        let place = PLACES.iter().find(|(_, place)| *place == field.place);
        let place = place.map(|(name, _)| *name).unwrap_or_default();
        out.push_str(&format!(
            "[[field]]\nplace = {}\nidentifier = {}\n",
            string(place),
            string(&field.identifier)
        ));
        if let Some(name) = &field.name {
            out.push_str(&format!("name = {}\n", string(name)));
        }
        let (kind, value) = match &field.value {
            Value::Text(text) => ("text", string(text)),
            Value::Integers(numbers) => ("integers", list(numbers.iter().map(i64::to_string))),
            Value::Fractions(fractions) => {
                let pairs = fractions
                    .iter()
                    .map(|(top, bottom)| format!("[{top}, {bottom}]"));
                ("fractions", list(pairs))
            }
            Value::Decimals(numbers) => ("decimals", list(numbers.iter().map(|n| decimal(*n)))),
            Value::Data(bytes) => ("data", string(&to_hex(bytes))),
        };
        out.push_str(&format!("{kind} = {value}\n\n"));
    }
    check_size(&out)?;
    Ok(out)
}

/// Reads the entry with this content.
pub fn read_metadata(content: &str) -> Result<Metadata, ProjectError> {
    check_size(content)?;
    let wrong = |at: usize, problem: &str| {
        let line = 1 + content.as_bytes()[..at.min(content.len())]
            .iter()
            .filter(|byte| **byte == b'\n')
            .count();
        ProjectError::Damaged(format!("metadata.toml, line {line}: {problem}"))
    };
    let file = DeTable::parse(content).map_err(|error| {
        let at = error.span().map_or(0, |span| span.start);
        // What the parser says could repeat the metadata.
        wrong(at, "this is not valid TOML")
    })?;
    let file = file.get_ref();
    if file.keys().any(|name| name.get_ref() != "field") {
        return Err(wrong(0, "only [[field]] blocks are allowed"));
    }
    let Some(fields) = file.get("field") else {
        return Ok(Metadata::default());
    };
    let Some(blocks) = fields.get_ref().as_array() else {
        return Err(wrong(
            fields.span().start,
            "\"field\" must be [[field]] blocks",
        ));
    };
    let fields = blocks.iter().map(|block| {
        let at = block.span().start;
        let table = block.get_ref().as_table();
        let table = table.ok_or_else(|| wrong(at, "a field must be a [[field]] block"))?;
        read_field(table).map_err(|problem| wrong(at, problem))
    });
    Ok(Metadata {
        fields: fields.collect::<Result<_, _>>()?,
    })
}

/// Checks that reading this entry takes a reasonable amount of memory.
fn check_size(content: &str) -> Result<(), ProjectError> {
    if content.len() as u64 > MAX_BYTES || count_separators(content) > MAX_SEPARATORS {
        return Err(ProjectError::TooMuch(TOO_MUCH));
    }
    Ok(())
}

/// Reads one field, or says what is wrong with it.
fn read_field(table: &DeTable<'_>) -> Result<Field, &'static str> {
    let text = |name| table.get(name).and_then(|value| value.get_ref().as_str());
    let place = PLACES.iter().find(|(name, _)| text("place") == Some(name));
    let (_, place) = place.ok_or("this field's \"place\" is missing or unknown")?;
    let identifier = text("identifier").ok_or("this field's \"identifier\" must be a text")?;
    let name = match table.get("name") {
        Some(_) => Some(text("name").ok_or("this field's \"name\" must be a text")?),
        None => None,
    };
    let mut kinds = VALUES
        .iter()
        .filter_map(|kind| Some((*kind, table.get(*kind)?)));
    let (Some((kind, value)), None) = (kinds.next(), kinds.next()) else {
        return Err(
            "this field must have exactly one of \"text\", \"integers\", \"fractions\", \"decimals\" \
             and \"data\"",
        );
    };
    // The place, the identifier and the value.
    if table.len() != 3 + usize::from(name.is_some()) {
        return Err("this field has something that does not belong there");
    }
    let value = read_value(kind, value.get_ref()).ok_or("this field's value is wrong")?;
    Ok(Field {
        place: *place,
        identifier: identifier.to_owned(),
        name: name.map(|name| Cow::Owned(name.to_owned())),
        value,
    })
}

/// The value of this kind. `None` if it is not one.
fn read_value(kind: &str, value: &DeValue<'_>) -> Option<Value> {
    Some(match kind {
        "text" => Value::Text(value.as_str()?.to_owned()),
        "integers" => Value::Integers(all(value, to_integer)?),
        "fractions" => Value::Fractions(all(value, |pair| {
            let pair = all(pair, to_integer)?;
            let [top, bottom] = pair[..] else {
                return None;
            };
            Some((top, bottom))
        })?),
        "decimals" => Value::Decimals(all(value, to_decimal)?),
        "data" => Value::Data(from_hex(value.as_str()?)?),
        _ => return None,
    })
}

/// Every value of a list, as `read` gives it.
fn all<T>(value: &DeValue<'_>, read: impl Fn(&DeValue<'_>) -> Option<T>) -> Option<Vec<T>> {
    let values = value.as_array()?.iter().map(Spanned::get_ref);
    values.map(read).collect()
}

/// A whole number of 64 bits, exactly.
fn to_integer(value: &DeValue<'_>) -> Option<i64> {
    let number = value.as_integer()?;
    i64::from_str_radix(number.as_str(), number.radix()).ok()
}

/// A decimal number, with the bits of one that is no number, which TOML would not keep.
fn decimal(number: f64) -> String {
    if number.is_nan() {
        string(&format!("{:016x}", number.to_bits()))
    } else {
        long_number(number)
    }
}

/// What [`decimal`] wrote.
fn to_decimal(value: &DeValue<'_>) -> Option<f64> {
    if let Some(bits) = value.as_str() {
        let bytes = from_hex(bits)?.try_into().ok()?;
        return Some(f64::from_bits(u64::from_be_bytes(bytes))).filter(|number| number.is_nan());
    }
    let number: f64 = value.as_float()?.as_str().parse().ok()?;
    (!number.is_nan()).then_some(number)
}

/// Bytes as two hexadecimal digits each.
fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let digits = bytes.iter().flat_map(|byte| [byte >> 4, byte & 15]);
    digits
        .map(|digit| char::from(DIGITS[usize::from(digit)]))
        .collect()
}

/// The bytes that these digits stand for.
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    let digit = |letter: u8| match letter {
        b'0'..=b'9' => Some(letter - b'0'),
        b'a'..=b'f' => Some(letter - b'a' + 10),
        _ => None,
    };
    let byte = |[high, low]: &[u8; 2]| Some(digit(*high)? << 4 | digit(*low)?);
    let bytes = pairs.iter().map(byte).collect::<Option<Vec<u8>>>()?;
    rest.is_empty().then_some(bytes)
}

#[cfg(test)]
pub mod tests {
    use std::error::Error;

    use super::*;

    /// A field for every place and every kind of value, and the values that are hardest to keep.
    pub fn example() -> Metadata {
        let values = [
            Value::Text("a \"name\"\\ with\0 control\u{7f}\r\n characters, é and 😀".to_owned()),
            Value::Text(String::new()),
            Value::Integers(vec![i64::MIN, -1, 0, i64::MAX]),
            Value::Integers(Vec::new()),
            Value::Fractions(vec![(-172, 100), (0, 0), (4_294_967_295, 1)]),
            Value::Fractions(Vec::new()),
            Value::Decimals(vec![0.1 + 0.2, -0.0, 5e-324, f64::MAX, f64::NEG_INFINITY]),
            Value::Decimals(vec![
                f64::NAN,
                -f64::NAN,
                f64::from_bits(0x7ff0_0000_0000_0001),
            ]),
            Value::Data((0..=255).collect()),
            Value::Data(Vec::new()),
        ];
        let fields = (0..).zip(values).map(|(at, value)| Field {
            place: PLACES[at % PLACES.len()].1,
            identifier: format!("tag {at:#06x}"),
            name: (at % 2 == 0).then(|| Cow::Owned(format!("Name {at}"))),
            value,
        });
        Metadata {
            fields: fields.collect(),
        }
    }

    /// The same with every number replaced by its bits, since one that is no number differs from itself.
    pub fn exact(metadata: &Metadata) -> Vec<(Field, Vec<u64>)> {
        let fields = metadata.fields.iter().cloned();
        fields
            .map(|mut field| match &mut field.value {
                Value::Decimals(numbers) => {
                    let bits = numbers.iter().map(|number| number.to_bits()).collect();
                    numbers.clear();
                    (field, bits)
                }
                _ => (field, Vec::new()),
            })
            .collect()
    }

    #[test]
    fn test_write_metadata_reads_back_the_same() -> Result<(), Box<dyn Error>> {
        let text = write_metadata(&example())?;
        assert_eq!(exact(&read_metadata(&text)?), exact(&example()));
        assert_eq!(read_metadata("")?, Metadata::default());
        assert_eq!(write_metadata(&Metadata::default())?, "");
        Ok(())
    }

    #[test]
    fn test_read_metadata_refuses_what_it_does_not_expect() {
        let start = "[[field]]\nplace = \"raw file\"\nidentifier = \"SECRET\"\n";
        let field = |rest: &str| format!("{start}{rest}");
        for content in [
            "SECRET = 1".to_owned(),
            "field = \"SECRET\"".to_owned(),
            "field = [\"SECRET\"]".to_owned(),
            "[[field]]\nplace = \"SECRET\"\nidentifier = \"x\"\ntext = \"\"".to_owned(),
            "[[field]]\nplace = \"raw file\"\nidentifier = 1\ntext = \"SECRET\"".to_owned(),
            field(""),
            field("text = \"SECRET\"\ndata = \"\""),
            field("text = \"SECRET\"\nSECRET = 1"),
            field("text = \"SECRET\"\ntext = \"SECRET\""),
            field("text = \"SECRET"),
            field("SECRET SECRET"),
            field("text = 1"),
            field("name = 1\ntext = \"SECRET\""),
            field("integers = [1, \"SECRET\"]"),
            field("integers = [9223372036854775808]"),
            field("integers = [1.0]"),
            field("integers = 1"),
            field("fractions = [[1, 2, 3]]"),
            field("fractions = [1, 2]"),
            field("decimals = [nan]"),
            field("decimals = [1]"),
            field("decimals = [\"3ff0000000000000\"]"),
            field("decimals = [\"7ff8\"]"),
            field("data = \"0\""),
            field("data = \"0G\""),
            field("data = \"é\""),
        ] {
            let result = read_metadata(&content);
            let Err(ProjectError::Damaged(problem)) = result else {
                panic!("{content}: {result:?}");
            };
            assert!(problem.starts_with("metadata.toml, line "), "{problem}");
            assert!(!problem.contains("SECRET"), "{problem}");
        }
    }

    #[test]
    fn test_read_metadata_limits_the_number_of_values() {
        for content in [
            format!("x = [{}]", "0,".repeat(MAX_SEPARATORS)),
            "[[field]]\n".repeat(MAX_SEPARATORS),
            "[".repeat(MAX_SEPARATORS + 1),
        ] {
            let result = read_metadata(&content);
            assert!(matches!(result, Err(ProjectError::TooMuch(_))));
        }
        // Nested deeply, but not too many.
        let nested = format!("field = {}", "[".repeat(MAX_SEPARATORS - 10));
        assert!(matches!(
            read_metadata(&nested),
            Err(ProjectError::Damaged(_))
        ));
        let long = Metadata {
            fields: vec![Field {
                place: Place::Unaccounted,
                identifier: String::new(),
                name: None,
                value: Value::Integers(vec![0; MAX_SEPARATORS]),
            }],
        };
        assert!(matches!(
            write_metadata(&long),
            Err(ProjectError::TooMuch(_))
        ));
    }
}
