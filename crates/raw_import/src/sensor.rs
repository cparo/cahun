//! The sensor values of an uncompressed raw file of the Fujifilm X-E3, and what the file and the
//! camera model say about them.

use std::ops::Range;

use editor_core::color::CameraColors;
use editor_core::metadata::{Place, Value};
use editor_core::sensor::{
    AspectRatio, Calibration, Crop, FilterColor, FilterLayout, SensorValues, TILE, Turn,
    WhiteBalance,
};

use crate::error::RawError;
use crate::reader::Reader;
use crate::tags::{self, Table};

/// The camera model that is supported, as its raw files name it.
pub const MODEL: &[u8] = b"X-E3";

/// The highest value the X-E3 records. The raw file does not state it. It was found in a photo with
/// large blown highlights, where the red, green and blue pixels all pile up at exactly this value.
const WHITE_LEVEL: u16 = 16382;

/// The matrix that turns CIE XYZ (D65) into the X-E3's own colors, times 10,000. The numbers are those of dcraw
/// 9.28 (<https://dechifro.org/dcraw/dcraw.c>), whose table is free for all uses.
const XYZ_TO_CAMERA: [[f64; 3]; 3] = [
    [11434.0, -4948.0, -1210.0],
    [-3746.0, 12042.0, 1903.0],
    [-666.0, 1479.0, 5235.0],
];

/// The bits of each sensor value, which is stored in 16.
const BITS: i64 = 14;

/// The most sensor values to read, to keep memory use bounded. The X-E3 has 25 million.
const MAX_VALUES: usize = 1 << 26;

/// Finds fields that have been read, by their tags.
struct Fields<'r, 'a> {
    reader: &'r Reader<'a>,
    /// Where the part of the file that holds them starts, for errors.
    position: usize,
}

/// Reads the sensor values that fill part of `block`, given a `reader` that has already read the
/// fields of the raw file's directory and of `block`. The photo needs this `turn` to be upright.
pub fn read(
    reader: &Reader<'_>,
    block: &Range<usize>,
    turn: Turn,
) -> Result<SensorValues, RawError> {
    let fields = Fields {
        reader,
        position: block.start,
    };
    let [width]: [usize; 1] = fields.sensor(0xf001)?;
    let [height]: [usize; 1] = fields.sensor(0xf002)?;
    let [bits]: [i64; 1] = fields.sensor(0xf003)?;
    let [offset] = fields.sensor(0xf007)?;
    let [length] = fields.sensor(0xf008)?;
    if bits != BITS {
        return Err(fields.damaged("its sensor values do not have 14 bits"));
    }
    let count = width
        .checked_mul(height)
        .filter(|count| *count <= MAX_VALUES)
        .ok_or_else(|| fields.damaged("its sensor is impossibly large"))?;
    if length != 2 * count {
        return Err(fields.damaged("the length of its sensor values does not match their number"));
    }
    let range = reader.range(block, offset, length, "the sensor values")?;
    let values = decode(reader.peek(range.clone()), range.start)?;

    let [top, left] = fields.raw_file(0x0110)?;
    let [crop_height, crop_width] = fields.raw_file(0x0111)?;
    let crop = Crop {
        top,
        left,
        width: crop_width,
        height: crop_height,
    };
    let black_levels: [u16; TILE * TILE] = fields.sensor(0xf00a)?;
    let [green, red, blue] = fields.sensor::<u16, 3>(0xf00e)?.map(f32::from);
    let dynamic_range_push = fields.dynamic_range_push()?;
    let calibration = Calibration {
        layout: fields.layout()?,
        // The black levels of every file examined are all equal, so their order is not confirmed.
        black_levels: tile(black_levels),
        white_level: WHITE_LEVEL,
        white_balance: WhiteBalance { red, green, blue },
        colors: CameraColors::from_xyz_to_camera(XYZ_TO_CAMERA)?,
        dynamic_range_push,
        // A full green pixel is white before the push, which then lifts it this far above.
        highlight_room: dynamic_range_push,
        turn,
        aspect_ratio: fields.aspect_ratio(&crop)?,
    };
    Ok(SensorValues::new(values, width, crop, calibration)?)
}

/// The 14-bit numbers in `bytes`, two bytes each with the least significant first. `position` is
/// where the bytes are in the file.
fn decode(bytes: &[u8], position: usize) -> Result<Vec<u16>, RawError> {
    let values: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    match values.iter().position(|value| value >> BITS != 0) {
        Some(at) => Err(RawError::damaged(
            "a sensor value has more than 14 bits",
            position + 2 * at,
        )),
        None => Ok(values),
    }
}

/// A list of the pixels of a tile, as its rows.
fn tile<T: Copy>(list: [T; TILE * TILE]) -> [[T; TILE]; TILE] {
    std::array::from_fn(|row| std::array::from_fn(|column| list[row * TILE + column]))
}

impl Fields<'_, '_> {
    /// An error about the fields as a whole.
    fn damaged(&self, problem: impl Into<String>) -> RawError {
        RawError::damaged(problem, self.position)
    }

    /// The error for a field that is missing or does not hold what it should.
    fn wrong(&self, name: Option<&'static str>) -> RawError {
        let name = name.unwrap_or("a needed field");
        self.damaged(format!("\"{name}\" is missing or not as it should be"))
    }

    /// The value of the first field with this place and display name.
    fn value(&self, place: Place, name: Option<&'static str>) -> Result<&Value, RawError> {
        self.reader
            .fields()
            .iter()
            .find(|field| field.place == place && name.is_some() && field.name.as_deref() == name)
            .map(|field| &field.value)
            .ok_or_else(|| self.wrong(name))
    }

    /// The whole numbers of a field that describes the sensor values.
    fn sensor<T: TryFrom<i64>, const N: usize>(&self, tag: u16) -> Result<[T; N], RawError> {
        self.numbers(Place::SensorValues, Table::Sensor.name(tag))
    }

    /// The whole numbers of a field of the raw file's own directory.
    fn raw_file<T: TryFrom<i64>, const N: usize>(&self, tag: u16) -> Result<[T; N], RawError> {
        self.numbers(Place::RawFile, tags::raf(tag))
    }

    /// A field's whole numbers, of which there must be `N`.
    fn numbers<T: TryFrom<i64>, const N: usize>(
        &self,
        place: Place,
        name: Option<&'static str>,
    ) -> Result<[T; N], RawError> {
        let Value::Integers(numbers) = self.value(place, name)? else {
            return Err(self.wrong(name));
        };
        numbers
            .iter()
            .map(|number| T::try_from(*number).ok())
            .collect::<Option<Vec<T>>>()
            .and_then(|numbers| numbers.try_into().ok())
            .ok_or_else(|| self.wrong(name))
    }

    /// The color filter layout. The file lists the pixels of the tile from last to first.
    fn layout(&self) -> Result<FilterLayout, RawError> {
        let name = tags::raf(0x0131);
        let Value::Data(bytes) = self.value(Place::RawFile, name)? else {
            return Err(self.wrong(name));
        };
        let colors: [FilterColor; TILE * TILE] = bytes
            .iter()
            .rev()
            .map(|code| match code {
                0 => Some(FilterColor::Red),
                1 => Some(FilterColor::Green),
                2 => Some(FilterColor::Blue),
                _ => None,
            })
            .collect::<Option<Vec<FilterColor>>>()
            .and_then(|colors| colors.try_into().ok())
            .ok_or_else(|| self.wrong(name))?;
        Ok(FilterLayout::new(tile(colors))?)
    }

    /// The aspect ratio set in the camera. It is that of the whole image, `crop`, if none is recorded or a side of it is
    /// not above zero.
    fn aspect_ratio(&self, crop: &Crop) -> Result<AspectRatio, RawError> {
        const TAG: u16 = 0x0115;
        let side = |side: &i64| u32::try_from(*side).ok().filter(|side| *side > 0);
        if self.value(Place::RawFile, tags::raf(TAG)).is_ok() {
            let sides: [i64; 2] = self.raw_file(TAG)?;
            if let [Some(height), Some(width)] = sides.each_ref().map(side) {
                return Ok(AspectRatio { width, height });
            }
        }
        let whole = [crop.width, crop.height].map(u32::try_from);
        let [Ok(width), Ok(height)] = whole else {
            return Err(self.damaged("its image is impossibly large"));
        };
        Ok(AspectRatio { width, height })
    }

    /// The dynamic range push, in stops. The file records it as a negative number.
    fn dynamic_range_push(&self) -> Result<f32, RawError> {
        let name = tags::raf(0x9650);
        match self.value(Place::RawFile, name)? {
            Value::Fractions(fractions) if fractions.len() == 1 && fractions[0].1 != 0 => {
                Ok((-fractions[0].0 as f64 / fractions[0].1 as f64) as f32)
            }
            _ => Err(self.wrong(name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::develop::{SensorStage, develop};
    use editor_core::frame::Framing;
    use editor_core::state::State;
    use editor_core::white_balance::{ChosenLight, Light};
    use editor_core::workers::Workers;

    use super::*;
    use crate::raf::read_sensor_values;
    use crate::test_file::{self, Entry};

    #[test]
    fn test_read_sensor_values_decodes_values_and_description() -> Result<(), Box<dyn Error>> {
        let sensor = read_sensor_values(&test_file::raf())?;
        let expected: Vec<u16> = (0..24).map(test_file::sensor_value).collect();
        assert_eq!(sensor.values(), expected);
        assert_eq!(sensor.width(), 6);
        let crop = Crop {
            top: 1,
            left: 2,
            width: 4,
            height: 3,
        };
        assert_eq!(sensor.crop(), crop);
        let calibration = sensor.calibration();
        assert_eq!(calibration.black_levels, [[1022; TILE]; TILE]);
        assert_eq!(calibration.white_level, 16382);
        let balance = WhiteBalance {
            red: 349.0,
            green: 302.0,
            blue: 1000.0,
        };
        assert_eq!(calibration.white_balance, balance);
        assert_eq!(calibration.dynamic_range_push, 1.72);
        assert_eq!(calibration.highlight_room, 1.72);
        assert_eq!(calibration.turn, Turn::None);
        let (width, height) = (16, 9);
        assert_eq!(calibration.aspect_ratio, AspectRatio { width, height });
        Ok(())
    }

    #[test]
    fn test_read_sensor_values_takes_a_missing_or_absurd_aspect_ratio_for_the_full_image()
    -> Result<(), Box<dyn Error>> {
        let mut file = test_file::raf();
        let field = [0x01, 0x15, 0, 4, 0, 9, 0, 16];
        let at = file.windows(8).position(|bytes| bytes == field);
        let at = at.ok_or("no aspect ratio")?;
        assert!(Framing::of(&read_sensor_values(&file)?).is_cropped());
        let whole = AspectRatio {
            width: 4,
            height: 3,
        };
        // The first number is the height.
        for (height, width) in [(0, 16), (9, 0), (0, 0)] {
            file[at + 5] = height;
            file[at + 7] = width;
            let sensor = read_sensor_values(&file)?;
            assert_eq!(sensor.calibration().aspect_ratio, whole);
        }
        // Below zero, far too wide, and far too high.
        for (height, width) in [
            ([0xff, 0xff], [0, 1]),
            ([0, 1], [0x7f, 0xff]),
            ([0x7f, 0xff], [0, 1]),
        ] {
            file[at + 4..at + 6].copy_from_slice(&height);
            file[at + 6..at + 8].copy_from_slice(&width);
            assert!(!Framing::of(&read_sensor_values(&file)?).is_cropped());
        }
        // Now another field, so that there is none.
        file[at + 1] = 0x16;
        let sensor = read_sensor_values(&file)?;
        assert_eq!(sensor.calibration().aspect_ratio, whole);
        assert!(!Framing::of(&sensor).is_cropped());
        Ok(())
    }

    #[test]
    fn test_xyz_to_camera_gives_back_every_temperature_and_tint_of_a_light()
    -> Result<(), Box<dyn Error>> {
        let colors = CameraColors::from_xyz_to_camera(XYZ_TO_CAMERA)?;
        for temperature in (2000..=15_000).step_by(100) {
            for tint in (-100..=100).step_by(10) {
                let chosen = ChosenLight::new(temperature as f32, tint as f32)?.light();
                let levels = chosen.levels(&colors);
                let all = [levels.red, levels.green, levels.blue];
                assert!(all.iter().all(|level| (1.0..=100.0).contains(level)));
                if all.iter().any(|level| *level >= 99.9) {
                    // Greener than any light, so the limit on the levels applies.
                    assert!(temperature < 2700 && tint > 50, "{chosen:?}");
                    continue;
                }
                let found = Light::from_levels(&levels, &colors).ok_or("no light")?;
                assert!(
                    (found.temperature / chosen.temperature - 1.0).abs() < 1e-3
                        && (found.tint - chosen.tint).abs() < 0.05,
                    "{chosen:?} came back as {found:?}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn test_read_sensor_values_reads_the_layout_from_last_to_first() -> Result<(), Box<dyn Error>> {
        let sensor = read_sensor_values(&test_file::raf())?;
        let layout = sensor.calibration().layout;
        let rows: Vec<String> = (0..TILE)
            .map(|row| {
                (0..TILE)
                    .map(|column| match layout.color(row, column) {
                        FilterColor::Red => 'R',
                        FilterColor::Green => 'G',
                        FilterColor::Blue => 'B',
                    })
                    .collect()
            })
            .collect();
        let expected = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"];
        assert_eq!(rows, expected);
        Ok(())
    }

    /// A raw file whose preview has only this orientation code.
    fn with_orientation(code: u16) -> Vec<u8> {
        let exif = test_file::tiff(&[Entry::short(0x0112, code)], 0, &[]);
        test_file::raf_with_preview(&test_file::jpeg(&exif, &[]))
    }

    #[test]
    fn test_read_sensor_values_finds_how_to_turn_the_photo() -> Result<(), Box<dyn Error>> {
        for (code, turn) in [
            (1, Turn::None),
            (3, Turn::Half),
            (6, Turn::Clockwise),
            (8, Turn::Counterclockwise),
        ] {
            let sensor = read_sensor_values(&with_orientation(code))?;
            assert_eq!(sensor.calibration().turn, turn, "code {code}");
        }
        // No preview at all.
        let sensor = read_sensor_values(&test_file::raf_with_preview(&[]))?;
        assert_eq!(sensor.calibration().turn, Turn::None);
        Ok(())
    }

    #[test]
    fn test_read_sensor_values_refuses_mirrored_and_unknown_orientations() {
        for code in [2, 4, 5, 7] {
            let result = read_sensor_values(&with_orientation(code));
            assert!(matches!(result, Err(RawError::Mirrored)), "{code}");
        }
        for code in [0, 9, 65535] {
            let result = read_sensor_values(&with_orientation(code));
            assert!(matches!(result, Err(RawError::Damaged { .. })), "{code}");
        }
    }

    #[test]
    fn test_read_sensor_values_needs_only_the_orientation_from_the_preview()
    -> Result<(), Box<dyn Error>> {
        let exif = test_file::tiff(&[Entry::short(0x0112, 6)], 0, &[]);
        let mut preview = test_file::jpeg(&exif, &[]);
        // Cut off after the orientation.
        preview.truncate(preview.len() - 8);
        let sensor = read_sensor_values(&test_file::raf_with_preview(&preview))?;
        assert_eq!(sensor.calibration().turn, Turn::Clockwise);
        // Cut off before it, so that nobody can tell.
        preview.truncate(20);
        let result = read_sensor_values(&test_file::raf_with_preview(&preview));
        assert!(matches!(result, Err(RawError::Damaged { .. })));
        Ok(())
    }

    #[test]
    fn test_read_sensor_values_says_compressed_files_are_not_supported() {
        let mut file = test_file::raf();
        file[0x6f] = 2;
        let result = read_sensor_values(&file);
        assert!(matches!(result, Err(RawError::Compressed)), "{result:?}");
        // Whatever else is different about them.
        file.truncate(0x100);
        assert!(matches!(
            read_sensor_values(&file),
            Err(RawError::Compressed)
        ));
    }

    #[test]
    fn test_read_sensor_values_rejects_other_cameras() {
        let mut file = test_file::raf();
        file[0x1c..0x20].copy_from_slice(b"X-T9");
        let result = read_sensor_values(&file);
        assert!(
            matches!(result, Err(RawError::CameraNotSupported)),
            "{result:?}"
        );
    }

    #[test]
    fn test_read_sensor_values_rejects_every_truncated_file() {
        let file = test_file::raf();
        for length in 0..file.len() {
            assert!(
                read_sensor_values(&file[..length]).is_err(),
                "{length} bytes"
            );
        }
    }

    #[test]
    fn test_read_sensor_values_survives_any_changed_byte() -> Result<(), Box<dyn Error>> {
        let original = test_file::raf();
        for at in 0..original.len() {
            for value in [0x00, 0x01, 0x7f, 0x80, 0xff, original[at] ^ 0x04] {
                let mut file = original.clone();
                file[at] = value;
                // Either result is right; a panic or endless loop is not.
                if let Ok(sensor) = read_sensor_values(&file) {
                    let workers = Workers::all();
                    let image = develop(&sensor, &SensorStage::default(), &workers)?.image;
                    let image = State::opening(&sensor).chain.apply(image, &workers)?;
                    let image = image.cut(&workers)?;
                    assert!(image.pixels().iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_decode_rejects_values_of_more_than_14_bits() {
        assert!(decode(&[0xff, 0x3f, 0, 0], 100).is_ok());
        let result = decode(&[0xff, 0x3f, 0, 0x40], 100);
        assert!(matches!(
            result,
            Err(RawError::Damaged { position: 102, .. })
        ));
    }
}
