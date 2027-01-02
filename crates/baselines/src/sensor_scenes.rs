//! Made-up sensor values for the sensor stage to start from.
//!
//! Like those in `scenes`, they use only sums, products, square roots and whole numbers, which every system
//! calculates alike.

use editor_core::color::CameraColors;
use editor_core::sensor::{
    AspectRatio, Calibration, Crop, FilterColor, FilterLayout, SensorValues, TILE, Turn,
    WhiteBalance,
};

use crate::error::BaselineError;
use crate::scenes::{random, smooth_step};

/// The rows and columns of a scene whose noise does not matter.
const SIDE: usize = 256;

/// The rows and columns of a scene whose noise is measured. That takes 40 areas of 48 x 48 pixels, and a little
/// more, at each of two brightnesses. 256 x 256 pixels are too few.
const NOISY_SIZE: [usize; 2] = [390, 486];

/// The first column of the brighter half of a noisy scene.
const BRIGHTER_FROM: usize = 240;

/// The rows and columns after which the noise repeats. It is a multiple of the layout's 6.
const NOISE_PERIOD: usize = 48;

/// The rows and columns after which the patterns on a noisy scene repeat. Each is no more than 48 x 48 pixels, so
/// that at least half of the areas that noise is measured in are smooth.
const PATTERN_PERIOD: [usize; 2] = [96, 48];

/// The place in the pattern of a noisy scene of this row and column. Near the borders, where there is no
/// pattern, it is the pattern's first place, which every pattern leaves empty.
fn in_pattern(row: usize, column: usize) -> (usize, usize) {
    let [height, width] = PATTERN_PERIOD;
    // The first 48 rows have no pattern, and then every other 48.
    let row = (row + height / 2) % height;
    if row < height / 2 && (width..9 * width).contains(&column) {
        (row, column % width)
    } else {
        (0, 0)
    }
}

/// The value of a pixel without light.
const BLACK: u16 = 1000;

/// The value of a full pixel.
const WHITE: u16 = 16_000;

/// The noise of a noisy scene: how much its variance grows with the signal, and the variance without light.
const NOISE: [f32; 2] = [4.0, 300.0];

/// The layout of Fujifilm's X-Trans sensors.
const X_TRANS: [&str; TILE] = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"];

/// The Bayer layout of most other cameras.
const BAYER: [&str; TILE] = ["RGRGRG", "GBGBGB", "RGRGRG", "GBGBGB", "RGRGRG", "GBGBGB"];

/// What a made-up camera is like, apart from the scene.
fn calibration(layout: [&str; TILE]) -> Result<Calibration, BaselineError> {
    let mut colors = [[FilterColor::Green; TILE]; TILE];
    for (row, letters) in layout.iter().enumerate() {
        for (column, letter) in letters.bytes().enumerate() {
            colors[row][column] = match letter {
                b'R' => FilterColor::Red,
                b'B' => FilterColor::Blue,
                _ => FilterColor::Green,
            };
        }
    }
    Ok(Calibration {
        layout: FilterLayout::new(colors)?,
        black_levels: [[BLACK; TILE]; TILE],
        white_level: WHITE,
        white_balance: WhiteBalance {
            red: 2.2,
            green: 1.0,
            blue: 1.7,
        },
        colors: CameraColors::from_xyz_to_camera([
            [1.1, -0.5, -0.1],
            [-0.4, 1.2, 0.2],
            [-0.1, 0.1, 0.5],
        ])?,
        dynamic_range_push: 0.0,
        highlight_room: 0.72,
        turn: Turn::None,
        aspect_ratio: AspectRatio {
            width: 3,
            height: 2,
        },
    })
}

/// What a sensor records of `light`, which gives red, green and blue at each row and column of `size` in the
/// camera's colors after white balance. 1 is white. Noise is added only with `noisy`.
fn record(
    [height, width]: [usize; 2],
    calibration: Calibration,
    noisy: bool,
    light: impl Fn(usize, usize) -> [f32; 3],
) -> Result<SensorValues, BaselineError> {
    let WhiteBalance { red, green, blue } = calibration.white_balance;
    let levels = [red, green, blue];
    let full = f32::from(WHITE - BLACK);
    let value = |at: usize| {
        let (row, column) = (at / width, at % width);
        let color = calibration.layout.color(row, column) as usize;
        let signal = full * light(row, column)[color] / levels[color];
        let noise = if noisy {
            let [per_signal, dark] = NOISE;
            // Each half of the image has its own noise.
            let half = u64::from(column >= BRIGHTER_FROM);
            let place = [row, column].map(|place| place % NOISE_PERIOD);
            (per_signal * signal + dark).sqrt() * normal(place, half)
        } else {
            0.0
        };
        let recorded = f32::from(BLACK) + signal + noise;
        recorded.round().clamp(0.0, f32::from(WHITE)) as u16
    };
    let crop = Crop {
        top: 0,
        left: 0,
        width,
        height,
    };
    let values = (0..height * width).map(value).collect();
    Ok(SensorValues::new(values, width, crop, calibration)?)
}

/// A normally distributed number with a mean of 0 and a variance of 1, always the same for the same place.
fn normal([row, column]: [usize; 2], number: u64) -> f32 {
    // The sum of 12 uniform numbers is close to it.
    let uniform = (0..12).map(|i| random(row, column, 12 * number + i));
    uniform.sum::<f32>() - 6.0
}

/// Smooth shading of an almost neutral gray, without noise.
pub fn smooth_gray() -> Result<SensorValues, BaselineError> {
    record([SIDE; 2], calibration(X_TRANS)?, false, |_, column| {
        let light = 0.01 + 0.9 * smooth_step(column as f32, -20.0, 276.0);
        [1.02 * light, light, 0.99 * light]
    })
}

/// Neutral lines from 1 to 4 pixels wide, across, down and along both diagonals, where demosaicing may make false
/// colors.
fn fine_lines(layout: [&str; TILE]) -> Result<SensorValues, BaselineError> {
    const PERIOD: usize = 96;
    record([SIDE; 2], calibration(layout)?, false, |row, column| {
        let (row, column) = (row % PERIOD, column % PERIOD);
        let thickness = 1 + 2 * row / PERIOD + 2 * (2 * column / PERIOD);
        let along = match (4 * row / PERIOD % 2, 4 * column / PERIOD % 2) {
            (0, 0) => row,
            (0, _) => column,
            (_, 0) => row + column,
            _ => PERIOD + row - column,
        };
        let light = if along / thickness % 2 == 0 {
            0.6
        } else {
            0.08
        };
        [light; 3]
    })
}

/// [`fine_lines`] on a sensor with the X-Trans layout.
pub fn fine_lines_x_trans() -> Result<SensorValues, BaselineError> {
    fine_lines(X_TRANS)
}

/// [`fine_lines`] on a sensor with the Bayer layout.
pub fn fine_lines_bayer() -> Result<SensorValues, BaselineError> {
    fine_lines(BAYER)
}

/// Diamonds of strong colors with hard edges, on gray.
pub fn colored_edges() -> Result<SensorValues, BaselineError> {
    const PERIOD: usize = 48;
    const COLORS: [[f32; 3]; 4] = [
        [0.5, 0.06, 0.05],
        [0.07, 0.35, 0.08],
        [0.1, 0.16, 0.5],
        [0.6, 0.5, 0.05],
    ];
    record([SIDE; 2], calibration(X_TRANS)?, false, |row, column| {
        let from_center = |place: usize| (place % PERIOD).abs_diff(PERIOD / 2);
        if from_center(row) + from_center(column) < 17 {
            COLORS[row / PERIOD % 2 * 2 + column / PERIOD % 2]
        } else {
            [0.3; 3]
        }
    })
}

/// A noisy scene of two almost neutral grays, each multiplied by `pattern` at each row and column.
fn noisy(pattern: impl Fn(usize, usize) -> f32) -> Result<SensorValues, BaselineError> {
    record(NOISY_SIZE, calibration(X_TRANS)?, true, |row, column| {
        let gray = if column < BRIGHTER_FROM { 0.018 } else { 0.22 };
        let light = gray * pattern(row, column);
        [1.02 * light, light, 0.99 * light]
    })
}

/// Hard edges, faint stripes and a thin line under noise, with smooth gray around them.
pub fn noisy_detail() -> Result<SensorValues, BaselineError> {
    noisy(detail)
}

/// The pattern of [`noisy_detail`].
fn detail(row: usize, column: usize) -> f32 {
    match in_pattern(row, column) {
        // A square with hard edges.
        (4..20, 4..20) => 1.5,
        // Faint stripes, 3 pixels wide.
        (4..20, 28..44) if column / 3 % 2 == 0 => 1.15,
        // A thin line.
        (30..32, 4..44) => 0.6,
        _ => 1.0,
    }
}

/// Hot pixels of several strengths under noise, beside bright details that must stay: a thin line and dots of
/// several pixels.
pub fn hot_pixels() -> Result<SensorValues, BaselineError> {
    with_hot_pixels(true)
}

/// Like [`hot_pixels`], without those close to the limit.
pub fn clear_hot_pixels() -> Result<SensorValues, BaselineError> {
    with_hot_pixels(false)
}

/// The scene of [`hot_pixels`], with those close to the limit or without.
fn with_hot_pixels(close_to_limit: bool) -> Result<SensorValues, BaselineError> {
    let scene = noisy(|row, column| match in_pattern(row, column) {
        (6, 4..44) => 3.0,
        (14..16, 10..12) | (14..17, 30..33) => 3.4,
        _ => 1.0,
    })?;
    let width = scene.width();
    let mut values = scene.values().to_vec();
    for (at, value) in values.iter_mut().enumerate() {
        let (row, column) = (at / width, at % width);
        let added = match in_pattern(row, column) {
            // In steps across the limit from which a pixel counts as hot, which depends on the brightness. Each
            // repeat of the pattern has steps between those of the others, so that a small change to the limit
            // shows.
            (line @ (20 | 45), place @ 4..44) if close_to_limit && place % 5 == 4 => {
                let step = place / 5 * 2 + usize::from(line == 45);
                let repeat = row / PATTERN_PERIOD[0] * 4 + column / PATTERN_PERIOD[1] % 4;
                let added = if column < BRIGHTER_FROM {
                    250 + 25 * step + 4 * repeat
                } else {
                    1200 + 110 * step + 14 * repeat
                };
                added as u16
            }
            // One whose neighbor rises a little more than chance allows, as in a detail.
            (28, 20) => 9000,
            (28, 21) => 1530,
            (28, 36) => 2000,
            (35, 13) => 5000,
            (36, 29) => 9000,
            (40, 41) => WHITE,
            // Two side by side.
            (42, 20) | (42, 21) => 6000,
            _ => 0,
        };
        *value = value.saturating_add(added).min(WHITE);
    }
    Ok(SensorValues::new(
        values,
        width,
        scene.crop(),
        *scene.calibration(),
    )?)
}

/// A blown highlight with a hard border on one side and a soft one on the other, on warm gray. The photo was
/// exposed a stop darker to protect it, and the camera was held upright.
pub fn blown_highlight() -> Result<SensorValues, BaselineError> {
    const PERIOD: usize = 84;
    let calibration = Calibration {
        dynamic_range_push: 1.0,
        highlight_room: 1.72,
        turn: Turn::Clockwise,
        ..calibration(X_TRANS)?
    };
    record([SIDE; 2], calibration, false, |row, column| {
        let (row, column) = (row % PERIOD, column as f32);
        let light = if (18..66).contains(&row) && column >= 50.0 {
            0.1 + 2.4 * smooth_step(column, 230.0, 90.0)
        } else {
            0.1
        };
        [1.1 * light, light, 0.8 * light]
    })
}
