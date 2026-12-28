//! Color spaces and the conversions between them.

use crate::error::SensorError;
use crate::image::{EncodedSrgb, LinearCamera, LinearSrgb, RgbImage};

/// Three rows of three numbers that turn one kind of color into another.
type Matrix = [[f64; 3]; 3];

/// Linear sRGB to CIE XYZ, both with D65 white (IEC 61966-2-1).
const SRGB_TO_XYZ: Matrix = [
    [0.4124, 0.3576, 0.1805],
    [0.2126, 0.7152, 0.0722],
    [0.0193, 0.1192, 0.9505],
];

/// How one camera model's colors relate to standard ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraColors {
    to_srgb: [[f32; 3]; 3],
}

impl CameraColors {
    /// The colors of a camera, given the matrix that turns CIE XYZ (D65) into its own red, green and
    /// blue. The scale of each row does not matter, since white balance sets it.
    ///
    /// # Errors
    ///
    /// When the matrix cannot be inverted.
    pub fn from_xyz_to_camera(xyz_to_camera: [[f64; 3]; 3]) -> Result<Self, SensorError> {
        let mut to_camera = multiply(&xyz_to_camera, &SRGB_TO_XYZ);
        for row in &mut to_camera {
            // After white balance, white must be (1, 1, 1) on both sides.
            let sum: f64 = row.iter().sum();
            *row = row.map(|number| number / sum);
        }
        let to_srgb = invert(&to_camera).ok_or(SensorError::BadColors)?;
        Ok(Self {
            to_srgb: to_srgb.map(|row| row.map(|number| number as f32)),
        })
    }

    /// Converts white-balanced camera colors to sRGB, still linear.
    pub(crate) fn to_linear_srgb(self, image: RgbImage<LinearCamera>) -> RgbImage<LinearSrgb> {
        image.map(|[r, g, b]| self.to_srgb.map(|row| row[0] * r + row[1] * g + row[2] * b))
    }
}

/// The matrix that applies `second`, then `first`.
fn multiply(first: &Matrix, second: &Matrix) -> Matrix {
    first.map(|row| [0, 1, 2].map(|column| (0..3).map(|i| row[i] * second[i][column]).sum::<f64>()))
}

/// The matrix that undoes `m`, if there is one.
fn invert(m: &Matrix) -> Option<Matrix> {
    // The determinant of what is left of `m` without one row and column, with its sign.
    let cofactor = |row: usize, column: usize| {
        let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
        let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let determinant: f64 = (0..3)
        .map(|column| m[0][column] * cofactor(0, column))
        .sum();
    (determinant.is_finite() && determinant.abs() > 1e-9)
        .then(|| [0, 1, 2].map(|row| [0, 1, 2].map(|column| cofactor(column, row) / determinant)))
}

/// Applies sRGB's tone encoding. Values below 0 and above 1 are kept.
pub fn encode_srgb(image: RgbImage<LinearSrgb>) -> RgbImage<EncodedSrgb> {
    image.map(|pixel| pixel.map(encode_value))
}

/// The sRGB encoding of one linear value (IEC 61966-2-1).
fn encode_value(linear: f32) -> f32 {
    if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    const CAMERA: Matrix = [[1.1, -0.5, -0.1], [-0.4, 1.2, 0.2], [-0.1, 0.1, 0.5]];

    #[test]
    fn test_invert_undoes_a_matrix() -> Result<(), Box<dyn Error>> {
        let inverse = invert(&CAMERA).ok_or("no inverse")?;
        for (row, numbers) in multiply(&inverse, &CAMERA).iter().enumerate() {
            for (column, number) in numbers.iter().enumerate() {
                let expected = if row == column { 1.0 } else { 0.0 };
                assert!((number - expected).abs() < 1e-12, "{row}, {column}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_from_xyz_to_camera_rejects_a_matrix_without_inverse() {
        for matrix in [[[1.0; 3]; 3], [[0.0; 3]; 3], [[f64::NAN; 3]; 3]] {
            let result = CameraColors::from_xyz_to_camera(matrix);
            assert_eq!(result, Err(SensorError::BadColors));
        }
    }

    #[test]
    fn test_to_linear_srgb_keeps_grays_and_finds_colors() -> Result<(), Box<dyn Error>> {
        let colors = CameraColors::from_xyz_to_camera(CAMERA)?;
        // What this camera records for pure sRGB red, balanced so that white is (1, 1, 1).
        let to_camera = multiply(&CAMERA, &SRGB_TO_XYZ);
        let red = to_camera.map(|row| (row[0] / row.iter().sum::<f64>()) as f32);
        let image = RgbImage::new(2, vec![[0.5; 3], red]).ok_or("no image")?;
        let converted = colors.to_linear_srgb(image);
        for (pixel, expected) in converted.pixels().iter().zip([[0.5; 3], [1.0, 0.0, 0.0]]) {
            for (value, expected) in pixel.iter().zip(expected) {
                assert!((value - expected).abs() < 1e-5, "{pixel:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_encode_value_matches_the_standard() {
        for (linear, encoded) in [(0.0, 0.0), (0.001, 0.012_92), (0.214_041, 0.5), (1.0, 1.0)] {
            assert!((encode_value(linear) - encoded).abs() < 1e-5, "{linear}");
        }
        assert!(encode_value(2.0) > 1.0);
        assert!(encode_value(-0.1) < 0.0);
    }
}
