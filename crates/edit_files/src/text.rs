//! Numbers and text as TOML writes them, so that they read back exactly.

/// A number that a TOML parser reads as a 64-bit one, and that is this one again once it is rounded to 32 bits.
/// It must not be NaN.
pub fn number(value: f32) -> String {
    let short = format!("{value:?}");
    // Rounding twice can, in rare cases, give a neighbor.
    if short
        .parse::<f64>()
        .is_ok_and(|read| read as f32 == value && read.is_finite())
    {
        short
    } else {
        long_number(value.into())
    }
}

/// A 64-bit number. It must not be NaN, which TOML does not keep exactly.
pub fn long_number(value: f64) -> String {
    // The shortest text that gives this number, always with a point or an exponent, or else "inf".
    format!("{value:?}")
}

/// Text in quotes.
pub fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' | '\\' => out.extend(['\\', character]),
            '\0'..='\u{1f}' | '\u{7f}' => {
                out.push_str(&format!("\\u{:04X}", u32::from(character)));
            }
            _ => out.push(character),
        }
    }
    out.push('"');
    out
}

/// A list of these values, which are TOML already.
pub fn list(values: impl IntoIterator<Item = String>) -> String {
    let values: Vec<String> = values.into_iter().collect();
    format!("[{}]", values.join(", "))
}

/// How many bytes of this TOML can start another value or table. Each of those takes far more memory once it is
/// read than it takes bytes in the file, so their number has to be limited where a file is large.
pub fn count_separators(content: &str) -> usize {
    let separates = |byte: &&u8| matches!(byte, b'\n' | b',' | b'=' | b'[' | b'{' | b'.');
    content.as_bytes().iter().filter(separates).count()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use toml::de::DeValue;

    use super::*;
    use crate::table::to_number;

    /// What a TOML parser makes of a number.
    fn read(text: &str) -> Result<f64, Box<dyn Error>> {
        let value = DeValue::parse(text)?;
        assert!(value.get_ref().is_float(), "{text}");
        Ok(to_number(value.get_ref()).ok_or("no number")?)
    }

    #[test]
    fn test_number_reads_back_bit_for_bit() -> Result<(), Box<dyn Error>> {
        let mut bits = 1_u32;
        let special = [
            0.0,
            -0.0,
            1.0,
            0.33,
            f32::MIN_POSITIVE,
            1e-45,
            f32::MAX,
            f32::MIN,
            16_777_216.0,
        ];
        let spread = (0..20_000).map(|_| {
            bits = bits.wrapping_mul(0x915f_77f5).wrapping_add(0x6d2b_79f5);
            f32::from_bits(bits)
        });
        for value in special.into_iter().chain(spread) {
            if value.is_finite() {
                let text = number(value);
                let found = read(&text)? as f32;
                assert_eq!(found.to_bits(), value.to_bits(), "{text}");
            }
        }
        assert_eq!(number(0.33), "0.33");
        Ok(())
    }

    #[test]
    fn test_long_number_reads_back_bit_for_bit() -> Result<(), Box<dyn Error>> {
        let mut bits = 1_u64;
        let special = [
            -0.0,
            5e-324,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.1 + 0.2,
        ];
        let spread = (0..20_000).map(|_| {
            bits = bits
                .wrapping_mul(0x5851_f42d_4c95_7f2d)
                .wrapping_add(0x1405_7b7e_f767_814f);
            f64::from_bits(bits)
        });
        for value in special.into_iter().chain(spread) {
            if !value.is_nan() {
                let text = long_number(value);
                assert_eq!(read(&text)?.to_bits(), value.to_bits(), "{text}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_string_reads_back_every_character() -> Result<(), Box<dyn Error>> {
        let all: String = ('\0'..='\u{2100}').chain(['\u{feff}', '😀']).collect();
        for text in [all.as_str(), "", "\"\"\"", "\\u0041", "a\r\nb\n"] {
            let written = string(text);
            assert!(!written.contains(['\n', '\r']));
            let value = DeValue::parse(&written)?;
            assert_eq!(value.get_ref().as_str(), Some(text));
        }
        Ok(())
    }
}
