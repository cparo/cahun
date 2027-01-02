//! Made-up images for edits to start from, 256 x 256 pixels in Oklab.
//!
//! They use only sums, products and whole numbers, which every system calculates alike. So a difference comes
//! from the code under test. Patterns repeat along the rows, so that Git can store the baselines in less space.

use editor_core::image::{Image, Oklab};

use crate::error::BaselineError;

/// The rows and columns of every scene here.
pub const SIDE: usize = 256;

/// Eight hues, evenly spread, as directions in Oklab's a and b.
const HUES: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [0.707, 0.707],
    [0.0, 1.0],
    [-0.707, 0.707],
    [-1.0, 0.0],
    [-0.707, -0.707],
    [0.0, -1.0],
    [0.707, -0.707],
];

/// An image with this color at each row and column.
fn image(color: impl Fn(usize, usize) -> [f32; 3]) -> Result<Image<Oklab>, BaselineError> {
    let places = (0..SIDE * SIDE).map(|at| color(at / SIDE, at % SIDE));
    Image::new(SIDE, places.collect()).ok_or(BaselineError::IncompleteImage)
}

/// Goes smoothly from 0 to 1 as `value` goes from `start` to `end`.
pub fn smooth_step(value: f32, start: f32, end: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A number from 0 to 1 that looks random, always the same for the same place and use.
pub fn random(row: usize, column: usize, number: u64) -> f32 {
    let mut state = (row as u64) << 40 | (column as u64) << 16 | number;
    for factor in [0xbf58_476d_1ce4_e5b9, 0x94d0_49bb_1331_11eb] {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        state = (state ^ (state >> 30)).wrapping_mul(factor);
    }
    ((state ^ (state >> 31)) >> 40) as f32 / (1 << 24) as f32
}

/// How far a place is from the nearest multiple of `period`, so that a pattern made from it is mirrored there.
fn folded(place: usize, period: usize) -> f32 {
    let within = place % period;
    within.min(period - within) as f32
}

/// Smooth shading of an almost neutral gray, from nearly black at the left to above white at the right.
pub fn smooth_gray() -> Result<Image<Oklab>, BaselineError> {
    image(|_, column| {
        let lightness = 0.02 + 1.28 * smooth_step(column as f32, -20.0, 276.0);
        [lightness, 0.006 * lightness, -0.004 * lightness]
    })
}

/// Bands of eight strong hues, each from nearly black at the left to far above white at the right.
pub fn strong_colors() -> Result<Image<Oklab>, BaselineError> {
    image(|row, column| {
        let lightness = 0.005 + 1.6 * column as f32 / SIDE as f32;
        let [a, b] = HUES[row * HUES.len() / SIDE];
        let chroma = 0.25 * smooth_step(lightness, 0.0, 0.7);
        [lightness, chroma * a, chroma * b]
    })
}

/// Hard edges at every angle around diamonds and squares, between light, dark, nearly black and above white, of
/// different colors.
pub fn hard_edges() -> Result<Image<Oklab>, BaselineError> {
    // The pattern is mirrored at the first and the last pixel, like the image when it is sharpened.
    const PERIOD: usize = 102;
    image(|row, column| {
        let (down, right) = (folded(row, PERIOD), folded(column, PERIOD));
        if down + right < 22.0 {
            [1.15, 0.0, 0.02]
        } else if down + 2.0 * right < 75.0 {
            [0.3, 0.08, -0.06]
        } else if down > 38.0 && right > 34.0 {
            [0.03, 0.01, 0.01]
        } else {
            [0.7, -0.05, 0.08]
        }
    })
}

/// Fine irregular texture on a greenish gray, from fainter than what sharpening leaves alone at the top to
/// stronger than where it levels off at the bottom.
pub fn fine_texture() -> Result<Image<Oklab>, BaselineError> {
    const PERIOD: usize = 30;
    image(|row, column| {
        let place = [row, column].map(|place| folded(place, PERIOD) as usize);
        let fine = random(place[0], place[1], 1) - 0.5;
        let coarse = random(place[0] / 3, place[1] / 3, 2) - 0.5;
        let strength = 0.01 + 0.4 * smooth_step(row as f32, 0.0, 255.0);
        [0.55 + strength * (fine + coarse) / 2.0, -0.04, 0.03]
    })
}
