//! The color profile that says an image is sRGB.
//!
//! It is built here from two standards: ICC.1:2022, for how a color profile is laid out, and
//! IEC 61966-2-1, for what sRGB is. Section numbers below are those of ICC.1:2022, which is at
//! <https://www.color.org/specification/ICC.1-2022-05.pdf>.

use editor_core::color::SRGB_TO_XYZ;

/// Three rows of three numbers that turn one kind of color into another.
type Matrix = [[f64; 3]; 3];

/// The white that a color profile relates all colors to, in CIE XYZ: D50 (7.2.16).
const PROFILE_WHITE: [f64; 3] = [0.9642, 1.0, 0.8249];

/// CIE XYZ to the cone responses of the linear Bradford model, by which colors are adapted from one white
/// to another (E.3).
const XYZ_TO_CONES: Matrix = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

/// The inverse of [`XYZ_TO_CONES`].
const CONES_TO_XYZ: Matrix = [
    [0.986_992_9, -0.147_054_3, 0.159_962_7],
    [0.432_305_3, 0.518_360_3, 0.049_291_2],
    [-0.008_528_7, 0.040_042_8, 0.968_486_7],
];

/// The name that other programs show. Some of them recognize sRGB by it.
const NAME: &str = "sRGB IEC61966-2.1";

/// The text in the tag for a copyright notice, which every color profile must have.
const COPYRIGHT: &str = "No copyright, use freely";

/// The size of the header, in bytes (7.2).
const HEADER_BYTES: usize = 128;

/// A color profile that describes sRGB, to embed in a file. It is the same every time.
pub fn srgb() -> Vec<u8> {
    let adaptation = adaptation_to_profile_white();
    let adapted = multiply(&adaptation, &SRGB_TO_XYZ);
    let primary = |column: usize| xyz(adapted.map(|row| row[column]));
    // Those required of a display with three primaries (8.2 and 8.4.3).
    let tags: [(&[&[u8; 4]], Vec<u8>); 8] = [
        (&[b"desc"], text(NAME)),
        (&[b"cprt"], text(COPYRIGHT)),
        (&[b"wtpt"], xyz(PROFILE_WHITE)),
        (&[b"chad"], numbers(b"sf32", &adaptation.concat())),
        (&[b"rXYZ"], primary(0)),
        (&[b"gXYZ"], primary(1)),
        (&[b"bXYZ"], primary(2)),
        // One curve, shared by all three colors.
        (&[b"rTRC", b"gTRC", b"bTRC"], tone_encoding()),
    ];

    // The tag table gives the name, place and size of each tag's data, which follows it (7.3).
    let count: usize = tags.iter().map(|(names, _)| names.len()).sum();
    let data_start = HEADER_BYTES + 4 + 12 * count;
    let mut table = to_u32(count).to_vec();
    let mut data = Vec::new();
    for (names, content) in &tags {
        for name in *names {
            table.extend_from_slice(*name);
            table.extend(to_u32(data_start + data.len()));
            table.extend(to_u32(content.len()));
        }
        data.extend_from_slice(content);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let mut profile = header(data_start + data.len());
    profile.extend(table);
    profile.extend(data);
    profile
}

/// The header of a color profile of this many bytes in all (7.2). Fields left at zero are not used.
fn header(size: usize) -> Vec<u8> {
    let mut header = vec![0; HEADER_BYTES];
    let mut put = |at: usize, bytes: &[u8]| header[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, &to_u32(size));
    // Version 4.4.
    put(8, &[4, 0x40, 0, 0]);
    // A display, its colors, and what they are related to.
    put(12, b"mntrRGB XYZ ");
    // When this color profile was first made: the year, month and day, then the time. Always the same, so
    // that the same image gives the same file.
    for (at, number) in [(24, 2027_u16), (26, 1), (28, 1)] {
        put(at, &number.to_be_bytes());
    }
    put(36, b"acsp");
    // Embedded in a file.
    put(44, &[0, 0, 0, 1]);
    for (at, value) in [68, 72, 76].into_iter().zip(PROFILE_WHITE) {
        put(at, &to_fixed(value));
    }
    header
}

/// What turns a color seen in sRGB's white (D65) into the one that looks the same in the color profile's
/// white (E.3).
fn adaptation_to_profile_white() -> Matrix {
    // White is red, green and blue all at 1.
    let cones = |white: [f64; 3]| XYZ_TO_CONES.map(|row| dot(row, white));
    let from = cones(SRGB_TO_XYZ.map(|row| row.iter().sum()));
    let to = cones(PROFILE_WHITE);
    let scaled = [0, 1, 2].map(|row| XYZ_TO_CONES[row].map(|value| value * to[row] / from[row]));
    multiply(&CONES_TO_XYZ, &scaled)
}

/// The matrix that does what `first` and then `then` do.
fn multiply(then: &Matrix, first: &Matrix) -> Matrix {
    then.map(|row| [0, 1, 2].map(|column| dot(row, first.map(|other| other[column]))))
}

/// The sum of the products of each pair of numbers.
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// A tag that holds one color in CIE XYZ (10.31).
fn xyz(color: [f64; 3]) -> Vec<u8> {
    numbers(b"XYZ ", &color)
}

/// A tag that holds the tone encoding of sRGB as a formula (10.18). From an encoded value x it gives light:
/// (a x + b) to the power of g, or c x below d.
fn tone_encoding() -> Vec<u8> {
    let (g, a, b, c, d) = (2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.040_45);
    let mut tag = start(b"para");
    // The number of the formula, and two bytes that are not used.
    tag.extend([0, 3, 0, 0]);
    tag.extend([g, a, b, c, d].into_iter().flat_map(to_fixed));
    tag
}

/// A tag that holds one text, in American English (10.15).
fn text(text: &str) -> Vec<u8> {
    let encoded: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let mut tag = start(b"mluc");
    // One record of 12 bytes: the language, then the size and place of the text, which follows.
    tag.extend(to_u32(1));
    tag.extend(to_u32(12));
    tag.extend(b"enUS");
    tag.extend(to_u32(encoded.len()));
    tag.extend(to_u32(28));
    tag.extend(encoded);
    tag
}

/// A tag of this type that holds only numbers.
fn numbers(kind: &[u8; 4], values: &[f64]) -> Vec<u8> {
    let mut tag = start(kind);
    tag.extend(values.iter().copied().flat_map(to_fixed));
    tag
}

/// The start of every tag: its type, and four bytes that are not used.
fn start(kind: &[u8; 4]) -> Vec<u8> {
    [*kind, [0; 4]].concat()
}

/// A number as color profiles hold it: 16 bits before the point and 16 after (4.6).
fn to_fixed(value: f64) -> [u8; 4] {
    ((value * 65536.0).round() as i32).to_be_bytes()
}

/// A count or a place as color profiles hold it. Nothing here comes near the limit.
fn to_u32(value: usize) -> [u8; 4] {
    (value as u32).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::color::encode_srgb;
    use editor_core::image::{Image, LinearSrgb};
    use editor_core::workers::Workers;

    use super::*;

    /// How close to other published values the numbers must be. Those start from whites with other roundings:
    /// 0.8252 and not 0.8249 for the blue of D50.
    const PUBLISHED: f64 = 5e-4;

    fn u32_at(bytes: &[u8], at: usize) -> Result<usize, Box<dyn Error>> {
        let bytes = bytes.get(at..at + 4).ok_or("cut off")?;
        Ok(u32::from_be_bytes(bytes.try_into()?) as usize)
    }

    /// The content of each tag, after its type and the four bytes not used.
    fn tag<'p>(profile: &'p [u8], name: &str, kind: &str) -> Result<&'p [u8], Box<dyn Error>> {
        for number in 0..u32_at(profile, 128)? {
            let entry = 132 + 12 * number;
            if &profile[entry..entry + 4] == name.as_bytes() {
                let (start, size) = (u32_at(profile, entry + 4)?, u32_at(profile, entry + 8)?);
                assert!(start.is_multiple_of(4));
                let content = profile.get(start..start + size).ok_or("cut off")?;
                assert_eq!(&content[..4], kind.as_bytes(), "{name}");
                assert_eq!(content[4..8], [0; 4]);
                return Ok(&content[8..]);
            }
        }
        Err(format!("no {name}").into())
    }

    fn fixed(bytes: &[u8]) -> Vec<f64> {
        let (numbers, _) = bytes.as_chunks();
        let fixed = |bytes: &[u8; 4]| f64::from(i32::from_be_bytes(*bytes)) / 65536.0;
        numbers.iter().map(fixed).collect()
    }

    #[test]
    fn test_srgb_has_a_complete_header() -> Result<(), Box<dyn Error>> {
        let profile = srgb();
        assert_eq!(u32_at(&profile, 0)?, profile.len());
        assert!(profile.len().is_multiple_of(4));
        assert_eq!(&profile[8..24], b"\x04\x40\0\0mntrRGB XYZ ");
        assert_eq!(&profile[36..40], b"acsp");
        // The white of every color profile, as the standard gives it.
        assert_eq!(
            profile[68..80],
            [0, 0, 0xf6, 0xd6, 0, 1, 0, 0, 0, 0, 0xd3, 0x2d]
        );
        assert_eq!(profile[80..128], [0; 48]);
        Ok(())
    }

    #[test]
    fn test_srgb_has_the_primaries_of_srgb() -> Result<(), Box<dyn Error>> {
        let profile = srgb();
        // sRGB's primaries adapted to D50, as <http://www.brucelindbloom.com> gives them.
        let published = [
            ("rXYZ", [0.436_074_7, 0.222_504_5, 0.013_932_2]),
            ("gXYZ", [0.385_064_9, 0.716_878_6, 0.097_104_5]),
            ("bXYZ", [0.143_080_4, 0.060_616_9, 0.714_173_3]),
        ];
        let mut white = [0.0; 3];
        for (name, expected) in published {
            let color = fixed(tag(&profile, name, "XYZ ")?);
            assert_eq!(color.len(), 3);
            for ((value, expected), sum) in color.iter().zip(expected).zip(&mut white) {
                assert!(
                    (value - expected).abs() < PUBLISHED,
                    "{name}: {value}, not {expected}"
                );
                *sum += value;
            }
        }
        // Together they must give white, or grays would have a tint.
        let expected = fixed(tag(&profile, "wtpt", "XYZ ")?);
        for (sum, expected) in white.iter().zip(expected) {
            assert!((sum - expected).abs() < 4e-5, "{sum}, not {expected}");
        }
        Ok(())
    }

    #[test]
    fn test_srgb_says_how_white_was_adapted() -> Result<(), Box<dyn Error>> {
        let profile = srgb();
        let matrix = fixed(tag(&profile, "chad", "sf32")?);
        // From D65 to D50, as <http://www.brucelindbloom.com> gives it.
        let published = [
            1.047_811_2,
            0.022_886_6,
            -0.050_127_0,
            0.029_542_4,
            0.990_484_4,
            -0.017_049_1,
            -0.009_234_5,
            0.015_043_6,
            0.752_131_6,
        ];
        assert_eq!(matrix.len(), published.len());
        for (value, expected) in matrix.iter().zip(published) {
            assert!(
                (value - expected).abs() < PUBLISHED,
                "{value}, not {expected}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_srgb_has_the_tone_encoding_that_images_are_given() -> Result<(), Box<dyn Error>> {
        let profile = srgb();
        let curve = tag(&profile, "rTRC", "para")?;
        assert_eq!(tag(&profile, "gTRC", "para")?, curve);
        assert_eq!(tag(&profile, "bTRC", "para")?, curve);
        assert_eq!(curve[..4], [0, 3, 0, 0]);
        let [g, a, b, c, d] = fixed(&curve[4..])[..] else {
            return Err("not 5 numbers".into());
        };
        let linear = [0.0, 0.001, 0.003, 0.0032, 0.01, 0.18, 0.5, 1.0];
        let pixels = linear.map(|value| [value; 3]).to_vec();
        let image: Image<LinearSrgb> = Image::new(1, pixels).ok_or("no image")?;
        for (pixel, expected) in encode_srgb(image, &Workers::all())?
            .pixels()
            .iter()
            .zip(linear)
        {
            let x = f64::from(pixel[0]);
            let light = if x >= d { (a * x + b).powf(g) } else { c * x };
            let expected = f64::from(expected);
            assert!((light - expected).abs() < 3e-5, "{light}, not {expected}");
        }
        Ok(())
    }

    #[test]
    fn test_srgb_has_a_name() -> Result<(), Box<dyn Error>> {
        let profile = srgb();
        for (name, expected) in [("desc", NAME), ("cprt", COPYRIGHT)] {
            let tag = tag(&profile, name, "mluc")?;
            let (units, _) = tag[20..].as_chunks();
            let units: Vec<u16> = units.iter().map(|b| u16::from_be_bytes(*b)).collect();
            assert_eq!(String::from_utf16(&units)?, expected);
        }
        Ok(())
    }

    #[test]
    fn test_cones_to_xyz_is_the_inverse() {
        for (row, values) in multiply(&CONES_TO_XYZ, &XYZ_TO_CONES).iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                let expected = f64::from(u8::from(row == column));
                assert!((value - expected).abs() < 1e-6, "{value}, not {expected}");
            }
        }
    }
}
