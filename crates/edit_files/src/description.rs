//! What is needed to use the sensor values of a project, and the version of its format: the entry
//! `project.toml`.

use editor_core::color::CameraColors;
use editor_core::sensor::{
    AspectRatio, Calibration, Crop, FilterColor, FilterLayout, SensorValues, TILE, Turn,
    WhiteBalance,
};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::error::{ProjectError, list as list_mistakes};
use crate::preset::{FORMAT_VERSION, add_toml_errors, read_format_version};
use crate::table::{Mistakes, Table, describe, quoted_list, to_number, to_whole_number};
use crate::text::{list, long_number, number, string};

/// The most sensor values in a project, to keep memory use bounded. The X-E3 has 25 million.
pub const MAX_VALUES: usize = 1 << 26;

/// Everything about the sensor values but the values.
#[derive(Debug, Clone, PartialEq)]
pub struct Description {
    /// The number of pixels in a row of the sensor.
    pub width: usize,
    /// The number of rows.
    pub height: usize,
    /// The part that makes the picture.
    pub crop: Crop,
    /// What the values mean.
    pub calibration: Calibration,
}

/// The name of each turn that makes an image upright.
const TURNS: [(&str, Turn); 4] = [
    ("none", Turn::None),
    ("clockwise", Turn::Clockwise),
    ("half", Turn::Half),
    ("counterclockwise", Turn::Counterclockwise),
];

/// The letter of each color in a filter layout.
const LETTERS: [(char, FilterColor); 3] = [
    ('R', FilterColor::Red),
    ('G', FilterColor::Green),
    ('B', FilterColor::Blue),
];

/// The name that a list gives this value. Every value has one.
fn name_of<N: Copy, T: PartialEq>(names: &[(N, T)], value: &T) -> Option<N> {
    let found = names.iter().find(|(_, named)| named == value);
    found.map(|(name, _)| *name)
}

/// The entry for these sensor values.
pub fn write_description(sensor: &SensorValues) -> String {
    let width = sensor.width();
    let height = sensor.values().len() / width;
    let crop = sensor.crop();
    // Named one by one, so that a new one cannot be forgotten here.
    let Calibration {
        layout,
        black_levels,
        white_level,
        white_balance,
        colors,
        dynamic_range_push,
        highlight_room,
        turn,
        aspect_ratio,
    } = sensor.calibration();
    let layout = list((0..TILE).map(|row| {
        let letters = (0..TILE).map(|column| name_of(&LETTERS, &layout.color(row, column)));
        string(&letters.flatten().collect::<String>())
    }));
    let black_levels = list(black_levels.map(|row| list(row.map(|level| level.to_string()))));
    let matrix = list(colors.xyz_to_camera().map(|row| list(row.map(long_number))));
    let turn = string(name_of(&TURNS, turn).unwrap_or_default());
    format!(
        "format_version = {FORMAT_VERSION}\n\n\
         [sensor_values]\n\
         width = {width}\n\
         height = {height}\n\
         crop = {{ top = {}, left = {}, width = {}, height = {} }}\n\
         color_filter_layout = {layout}\n\
         black_levels = {black_levels}\n\
         white_level = {white_level}\n\
         white_balance = {{ red = {}, green = {}, blue = {} }}\n\
         xyz_to_camera = {matrix}\n\
         dynamic_range_push = {}\n\
         highlight_room = {}\n\
         turn = {turn}\n\
         aspect_ratio = {{ width = {}, height = {} }}\n",
        crop.top,
        crop.left,
        crop.width,
        crop.height,
        number(white_balance.red),
        number(white_balance.green),
        number(white_balance.blue),
        number(*dynamic_range_push),
        number(*highlight_room),
        aspect_ratio.width,
        aspect_ratio.height,
    )
}

/// Reads the entry with this content.
pub fn read_description(content: &str) -> Result<Description, ProjectError> {
    let mut mistakes = Mistakes::new(content.as_bytes());
    let (file, errors) = DeTable::parse_recoverable(content);
    if !errors.is_empty() {
        add_toml_errors(&mut mistakes, &errors);
        return Err(damaged(mistakes));
    }
    let mut table = Table::new(file.get_ref(), 0..0, "");
    if !read_format_version(&mut table, &mut mistakes) {
        // The rest may mean something else there.
        let version = table.get("format_version");
        let version = version.map(|value| describe(value.get_ref()));
        return Err(ProjectError::NewerFormat(version.unwrap_or_default()));
    }
    const NAME: &str = "sensor_values";
    const ALLOWED: &str = "a [sensor_values] table";
    let description = match table.get(NAME) {
        None => {
            table.add_missing(&mut mistakes, NAME, ALLOWED);
            None
        }
        Some(value) => match value.get_ref() {
            DeValue::Table(entries) => {
                let mut inner = Table::new(entries, value.span(), "sensor values");
                let description = read_sensor_table(&mut inner, &mut mistakes);
                inner.finish(&mut mistakes);
                description
            }
            _ => {
                table.add_wrong(&mut mistakes, NAME, value, ALLOWED);
                None
            }
        },
    };
    table.finish(&mut mistakes);
    match description {
        Some(description) if mistakes.count() == 0 => Ok(description),
        _ => Err(damaged(mistakes)),
    }
}

/// The error for an entry with these mistakes.
fn damaged(mistakes: Mistakes) -> ProjectError {
    let mistakes = list_mistakes(&mistakes.into_sorted());
    ProjectError::Damaged(format!("project.toml is wrong:\n{mistakes}"))
}

/// Reads the `[sensor_values]` table. `None` if any of it is missing or wrong, which is noted. What the parts
/// must be together is for [`SensorValues::new`] to check.
fn read_sensor_table(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Option<Description> {
    // No part is skipped after a mistake, so that all are listed.
    let size = "a whole number above 0";
    let whole = "a whole number";
    let width = required(table, mistakes, "width", size, to_size);
    let height = required(table, mistakes, "height", size, to_size);
    let allowed = "{ top, left, width, height }, each a whole number";
    let crop = required(table, mistakes, "crop", allowed, |value| {
        named(value, ["top", "left", "width", "height"], to_whole::<u32>)
    });
    let allowed = "6 texts of 6 letters, each R, G or B, with every color in every 3x3 block";
    let layout = required(table, mistakes, "color_filter_layout", allowed, to_layout);
    let allowed = "6 lists of 6 whole numbers from 0 to 65535";
    let black_levels = required(table, mistakes, "black_levels", allowed, |value| {
        matrix(value, to_whole::<u16>)
    });
    let allowed = "a whole number from 0 to 65535";
    let white_level = required(table, mistakes, "white_level", allowed, to_whole::<u16>);
    let allowed = "{ red, green, blue }, each a number";
    let white_balance = required(table, mistakes, "white_balance", allowed, |value| {
        named(value, ["red", "green", "blue"], to_f32)
    });
    let allowed = "3 lists of 3 numbers that make a matrix a camera can have";
    let colors = required(table, mistakes, "xyz_to_camera", allowed, |value| {
        CameraColors::from_xyz_to_camera(matrix(value, to_number)?).ok()
    });
    let push = required(table, mistakes, "dynamic_range_push", "a number", to_f32);
    let room = required(table, mistakes, "highlight_room", "a number", to_f32);
    let allowed = quoted_list(TURNS.iter().map(|(name, _)| *name), "or");
    let turn = required(table, mistakes, "turn", &allowed, |value| {
        let text = value.as_str()?;
        let found = TURNS.iter().find(|(name, _)| *name == text);
        found.map(|(_, turn)| *turn)
    });
    let allowed = format!("{{ width, height }}, each {whole}");
    let aspect_ratio = required(table, mistakes, "aspect_ratio", &allowed, |value| {
        named(value, ["width", "height"], to_whole::<u32>)
    });

    let [top, left, crop_width, crop_height] = crop?.map(usize::try_from);
    let [red, green, blue] = white_balance?;
    let [ratio_width, ratio_height] = aspect_ratio?;
    Some(Description {
        width: width?,
        height: height?,
        crop: Crop {
            top: top.ok()?,
            left: left.ok()?,
            width: crop_width.ok()?,
            height: crop_height.ok()?,
        },
        calibration: Calibration {
            layout: layout?,
            black_levels: black_levels?,
            white_level: white_level?,
            white_balance: WhiteBalance { red, green, blue },
            colors: colors?,
            dynamic_range_push: push?,
            highlight_room: room?,
            turn: turn?,
            aspect_ratio: AspectRatio {
                width: ratio_width,
                height: ratio_height,
            },
        },
    })
}

/// The value with this name, as `read` gives it. Notes a mistake if it is missing or `read` gives nothing.
fn required<T>(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    name: &'static str,
    allowed: &str,
    read: impl FnOnce(&DeValue<'_>) -> Option<T>,
) -> Option<T> {
    let Some(value) = table.get(name) else {
        table.add_missing(mistakes, name, allowed);
        return None;
    };
    let found = read(value.get_ref());
    if found.is_none() {
        table.add_wrong(mistakes, name, value, allowed);
    }
    found
}

/// The value as a whole number of this type.
fn to_whole<T: TryFrom<u32>>(value: &DeValue<'_>) -> Option<T> {
    let number = to_whole_number(value)?;
    let range = 0.0..=f64::from(u32::MAX);
    range
        .contains(&number)
        .then(|| T::try_from(number as u32).ok())?
}

/// The value as a width or height.
fn to_size(value: &DeValue<'_>) -> Option<usize> {
    usize::try_from(to_whole::<u32>(value)?)
        .ok()
        .filter(|size| *size > 0)
}

/// The value as a 32-bit number. Whether it is a plausible one is checked with the others.
fn to_f32(value: &DeValue<'_>) -> Option<f32> {
    Some(to_number(value)? as f32)
}

/// The values of a list, if there are as many as this.
fn array<T, const N: usize>(
    value: &DeValue<'_>,
    read: impl Fn(&DeValue<'_>) -> Option<T>,
) -> Option<[T; N]> {
    let values = value.as_array()?;
    // Checked first, as a list can be very long.
    if values.len() != N {
        return None;
    }
    let values: Option<Vec<T>> = values.iter().map(|v| read(v.get_ref())).collect();
    values?.try_into().ok()
}

/// The values of a list of lists, each with as many as there are lists.
fn matrix<T, const N: usize>(
    value: &DeValue<'_>,
    read: impl Fn(&DeValue<'_>) -> Option<T>,
) -> Option<[[T; N]; N]> {
    array(value, |row| array(row, &read))
}

/// The values of a table that has exactly these names.
fn named<T, const N: usize>(
    value: &DeValue<'_>,
    names: [&str; N],
    read: impl Fn(&DeValue<'_>) -> Option<T>,
) -> Option<[T; N]> {
    let table = value.as_table()?;
    if table.len() != N {
        return None;
    }
    let values = names.map(|name| table.get(name).map(Spanned::get_ref).and_then(&read));
    let values: Option<Vec<T>> = values.into_iter().collect();
    values?.try_into().ok()
}

/// The value as a filter layout.
fn to_layout(value: &DeValue<'_>) -> Option<FilterLayout> {
    let rows: [[FilterColor; TILE]; TILE] = array(value, |row| {
        let text = row.as_str().filter(|text| text.len() == TILE)?;
        let color = |letter| {
            let found = LETTERS.iter().find(|(known, _)| *known == letter);
            found.map(|(_, color)| *color)
        };
        let colors: Option<Vec<FilterColor>> = text.chars().map(color).collect();
        colors?.try_into().ok()
    })?;
    FilterLayout::new(rows).ok()
}

#[cfg(test)]
pub mod tests {
    use std::error::Error;

    use super::*;

    /// The description of a small sensor in which no two numbers are the same by chance.
    pub fn example() -> Result<Description, Box<dyn Error>> {
        let text = "RBGBRGGGRGGBGGBGGRBRGRBGGGBGGRGGRGGB".as_bytes();
        let color = |row: usize, column: usize| match text[row * TILE + column] {
            b'R' => FilterColor::Red,
            b'B' => FilterColor::Blue,
            _ => FilterColor::Green,
        };
        let tile = std::array::from_fn(|row| std::array::from_fn(|column| color(row, column)));
        Ok(Description {
            width: 13,
            height: 11,
            crop: Crop {
                top: 1,
                left: 2,
                width: 10,
                height: 9,
            },
            calibration: Calibration {
                layout: FilterLayout::new(tile)?,
                black_levels: std::array::from_fn(|row| {
                    std::array::from_fn(|column| (1000 + row * TILE + column) as u16)
                }),
                white_level: 16_382,
                white_balance: WhiteBalance {
                    red: 349.1,
                    green: 302.2,
                    blue: 1000.3,
                },
                colors: CameraColors::from_xyz_to_camera([
                    [11_434.1, -4948.2, -1210.3],
                    [-3746.4, 12_042.5, 1903.6],
                    [-666.7, 1479.8, 5235.9],
                ])?,
                dynamic_range_push: 1.72,
                highlight_room: 1.71,
                turn: Turn::Clockwise,
                aspect_ratio: AspectRatio {
                    width: 16,
                    height: 9,
                },
            },
        })
    }

    /// Sensor values with this description.
    pub fn sensor(description: &Description) -> Result<SensorValues, Box<dyn Error>> {
        let count = description.width * description.height;
        let values = (0..count).map(|at| (at * 457 % 65_536) as u16).collect();
        let Description {
            width,
            crop,
            calibration,
            ..
        } = *description;
        Ok(SensorValues::new(values, width, crop, calibration)?)
    }

    #[test]
    fn test_write_description_reads_back_the_same() -> Result<(), Box<dyn Error>> {
        let mut example = example()?;
        for turn in TURNS.map(|(_, turn)| turn) {
            example.calibration.turn = turn;
            let text = write_description(&sensor(&example)?);
            assert_eq!(read_description(&text)?, example);
        }
        Ok(())
    }

    #[test]
    fn test_read_description_needs_every_part() -> Result<(), Box<dyn Error>> {
        let text = write_description(&sensor(&example()?)?);
        let lines: Vec<&str> = text.lines().collect();
        for (left_out, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let mut rest = lines.clone();
            rest.remove(left_out);
            let result = read_description(&rest.join("\n"));
            assert!(matches!(result, Err(ProjectError::Damaged(_))), "{line}");
        }
        Ok(())
    }

    #[test]
    fn test_read_description_lists_every_mistake() -> Result<(), Box<dyn Error>> {
        let text = write_description(&sensor(&example()?)?);
        let wrong = [
            ("width = 13\n", "width = 0\n"),
            ("height = 11\n", "height = 1.5\n"),
            ("top = 1,", "top = -1,"),
            ("\"RBGBRG\"", "\"RBGBRX\""),
            ("[[1000,", "[[65536,"),
            ("white_level = 16382", "white_level = 1e99"),
            ("red = 349.1,", ""),
            ("[[11434.1,", "[[nan,"),
            ("_push = 1.72", "_push = \"1.72\""),
            ("room = 1.71", "room = [1.71]"),
            ("\"clockwise\"", "\"up\""),
            ("{ width = 16,", "{ depth = 1, width = 16,"),
        ];
        let mut all = text.clone();
        for (right, wrong) in wrong {
            assert!(text.contains(right), "{right}");
            all = all.replacen(right, wrong, 1);
            let one = read_description(&text.replacen(right, wrong, 1));
            let one = one.err().ok_or("accepted")?.to_string();
            assert_eq!(one.lines().count(), 2, "{one}");
        }
        let all = read_description(&all).err().ok_or("accepted")?.to_string();
        assert_eq!(all.lines().count(), 1 + wrong.len(), "{all}");
        Ok(())
    }

    #[test]
    fn test_read_description_says_when_the_format_is_newer() -> Result<(), Box<dyn Error>> {
        let result = read_description("format_version = 2\nanything = 1");
        let error = result.err().ok_or("accepted")?;
        assert!(matches!(&error, ProjectError::NewerFormat(version) if version == "2"));
        assert!(error.to_string().contains("newer Cahun"), "{error}");
        for other in ["0", "\"1\"", "1.5"] {
            let result = read_description(&format!("format_version = {other}"));
            assert!(matches!(result, Err(ProjectError::Damaged(_))), "{other}");
        }
        Ok(())
    }
}
