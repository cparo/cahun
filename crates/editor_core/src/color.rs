//! Color spaces and the conversions between them.

use crate::error::{Abandoned, SensorError};
use crate::image::{EncodedSrgb, Image, LinearCamera, LinearRec2020, LinearSrgb, Oklab};
use crate::workers::Workers;

/// Three rows of three numbers that turn one kind of color into another.
type Matrix = [[f64; 3]; 3];

/// Linear sRGB to CIE XYZ, both with D65 white (IEC 61966-2-1).
pub const SRGB_TO_XYZ: [[f64; 3]; 3] = [
    [0.4124, 0.3576, 0.1805],
    [0.2126, 0.7152, 0.0722],
    [0.0193, 0.1192, 0.9505],
];

/// Linear sRGB to the responses of the eye's three kinds of cone, as Oklab models them. These four
/// matrices are those its author published (<https://bottosson.github.io/posts/oklab/>).
const SRGB_TO_CONES: [[f32; 3]; 3] = [
    [0.412_221_46, 0.536_332_55, 0.051_445_995],
    [0.211_903_5, 0.680_699_5, 0.107_396_96],
    [0.088_302_46, 0.281_718_85, 0.629_978_7],
];

/// The cube roots of the cone responses to Oklab.
const CONE_ROOTS_TO_OKLAB: [[f32; 3]; 3] = [
    [0.210_454_26, 0.793_617_8, -0.004_072_047],
    [1.977_998_5, -2.428_592_2, 0.450_593_7],
    [0.025_904_037, 0.782_771_77, -0.808_675_77],
];

/// Oklab to the cube roots of the cone responses.
const OKLAB_TO_CONE_ROOTS: [[f32; 3]; 3] = [
    [1.0, 0.396_337_78, 0.215_803_76],
    [1.0, -0.105_561_346, -0.063_854_17],
    [1.0, -0.089_484_18, -1.291_485_5],
];

/// The cone responses to linear sRGB.
const CONES_TO_SRGB: [[f32; 3]; 3] = [
    [4.076_741_7, -3.307_711_6, 0.230_969_94],
    [-1.268_438, 2.609_757_4, -0.341_319_38],
    [-0.004_196_086_3, -0.703_418_6, 1.707_614_7],
];

/// Linear Rec. 2020 to the cone responses. This is [`SRGB_TO_CONES`] after Rec. 2020 is turned into sRGB, with both spaces'
/// matrices calculated from their primaries and D65 white (ITU-R BT.2020, IEC 61966-2-1).
const REC_2020_TO_CONES: [[f32; 3]; 3] = [
    [0.616_755_8, 0.360_198_4, 0.023_045_815],
    [0.265_133_06, 0.635_839_4, 0.099_027_57],
    [0.100_102_63, 0.203_906_52, 0.695_990_86],
];

/// The cone responses to linear Rec. 2020.
const CONES_TO_REC_2020: [[f32; 3]; 3] = [
    [2.139_906_6, -1.246_389_5, 0.106_482_77],
    [-0.884_735_9, 2.163_231, -0.278_495_13],
    [-0.048_573_76, -0.454_503_15, 1.503_076_9],
];

/// How far outside 0 to 1 a linear value may be from rounding alone. Without this, rounding could push
/// a strong blue out of range and cost it much of its chroma.
const ROUNDING: f32 = 1e-5;

/// The largest plausible number in the matrix from white-balanced camera colors to sRGB. Those of real cameras
/// are about 2.
const MAX_CAMERA_TO_SRGB: f64 = 1000.0;

/// How one camera model's colors relate to standard ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraColors {
    /// From white-balanced camera colors.
    to_srgb: [[f32; 3]; 3],
    /// From CIE XYZ to camera colors without white balance.
    xyz_to_camera: Matrix,
    /// The reverse.
    camera_to_xyz: Matrix,
}

impl CameraColors {
    /// The colors of a camera, given the matrix that turns CIE XYZ (D65) into its own red, green and
    /// blue. The scale of the whole matrix does not matter, but the rows' scales compared with each other
    /// set how the camera sees the color of a light.
    ///
    /// # Errors
    ///
    /// When the matrix cannot be inverted, or is so close to it that no camera can have it.
    pub fn from_xyz_to_camera(xyz_to_camera: [[f64; 3]; 3]) -> Result<Self, SensorError> {
        let mut to_camera = multiply(&xyz_to_camera, &SRGB_TO_XYZ);
        for row in &mut to_camera {
            // After white balance, white must be (1, 1, 1) on both sides.
            let sum: f64 = row.iter().sum();
            *row = row.map(|number| number / sum);
        }
        let to_srgb = invert(&to_camera).ok_or(SensorError::BadColors)?;
        // Written so that it also rejects NaN.
        let plausible = -MAX_CAMERA_TO_SRGB..=MAX_CAMERA_TO_SRGB;
        if !to_srgb.iter().flatten().all(|n| plausible.contains(n)) {
            return Err(SensorError::BadColors);
        }
        let camera_to_xyz = invert(&xyz_to_camera).ok_or(SensorError::BadColors)?;
        Ok(Self {
            to_srgb: to_srgb.map(|row| row.map(|number| number as f32)),
            xyz_to_camera,
            camera_to_xyz,
        })
    }

    /// The matrix these colors were made from.
    pub fn xyz_to_camera(&self) -> [[f64; 3]; 3] {
        self.xyz_to_camera
    }

    /// What the camera records of a light with this CIE XYZ, without white balance.
    pub(crate) fn camera_from_xyz(&self, xyz: [f64; 3]) -> [f64; 3] {
        self.xyz_to_camera.map(|row| weigh(row, xyz))
    }

    /// The CIE XYZ of a light of which the camera records this, without white balance.
    pub(crate) fn xyz_from_camera(&self, recorded: [f64; 3]) -> [f64; 3] {
        self.camera_to_xyz.map(|row| weigh(row, recorded))
    }

    /// Converts white-balanced camera colors to sRGB, still linear.
    pub(crate) fn to_linear_srgb(
        self,
        image: Image<LinearCamera>,
        workers: &Workers,
    ) -> Result<Image<LinearSrgb>, Abandoned> {
        image.map(workers, |pixel| apply(&self.to_srgb, pixel))
    }

    /// The matrix that turns white-balanced camera colors into CIE XYZ, each divided by that of white. So
    /// white is (1, 1, 1).
    pub(crate) fn to_xyz(self) -> [[f32; 3]; 3] {
        let to_srgb = self.to_srgb.map(|row| row.map(f64::from));
        multiply(&SRGB_TO_XYZ, &to_srgb).map(|row| {
            let white: f64 = row.iter().sum();
            row.map(|number| (number / white) as f32)
        })
    }
}

/// The sum of these values, each times its weight.
fn weigh(weights: [f64; 3], values: [f64; 3]) -> f64 {
    weights[0] * values[0] + weights[1] * values[1] + weights[2] * values[2]
}

/// The color that a matrix turns this one into.
fn apply(matrix: &[[f32; 3]; 3], [x, y, z]: [f32; 3]) -> [f32; 3] {
    matrix.map(|row| row[0] * x + row[1] * y + row[2] * z)
}

/// Converts linear sRGB to Oklab. No value is limited.
pub(crate) fn to_oklab(
    image: Image<LinearSrgb>,
    workers: &Workers,
) -> Result<Image<Oklab>, Abandoned> {
    image.map(workers, oklab_from_srgb)
}

/// The Oklab color of one linear sRGB color, which may lie outside sRGB.
fn oklab_from_srgb(srgb: [f32; 3]) -> [f32; 3] {
    apply(
        &CONE_ROOTS_TO_OKLAB,
        apply(&SRGB_TO_CONES, srgb).map(f32::cbrt),
    )
}

/// The linear sRGB color of one Oklab color. Colors outside sRGB give values below 0 or above 1.
pub(crate) fn srgb_from_oklab(oklab: [f32; 3]) -> [f32; 3] {
    apply(
        &CONES_TO_SRGB,
        apply(&OKLAB_TO_CONE_ROOTS, oklab).map(|root| root * root * root),
    )
}

/// Converts an image to linear Rec. 2020, where an edit can mix its light. No value is limited.
pub(crate) fn to_rec_2020(
    image: Image<Oklab>,
    workers: &Workers,
) -> Result<Image<LinearRec2020>, Abandoned> {
    image.map(workers, rec_2020_from_oklab)
}

/// The linear Rec. 2020 color of one Oklab color. Colors outside that space give values below 0 or above 1.
fn rec_2020_from_oklab(oklab: [f32; 3]) -> [f32; 3] {
    apply(
        &CONES_TO_REC_2020,
        apply(&OKLAB_TO_CONE_ROOTS, oklab).map(|root| root * root * root),
    )
}

/// The Oklab color of one linear Rec. 2020 color, which may lie outside that space.
pub(crate) fn oklab_from_rec_2020(rec_2020: [f32; 3]) -> [f32; 3] {
    apply(
        &CONE_ROOTS_TO_OKLAB,
        apply(&REC_2020_TO_CONES, rec_2020).map(f32::cbrt),
    )
}

/// Converts a finished image to linear sRGB for export, with every value from 0 to 1.
///
/// A color outside sRGB keeps its lightness and hue, and its chroma is lowered only until it just
/// fits. Lightness above white becomes white, and below black, black. Other colors do not change.
///
/// # Errors
///
/// When the work was abandoned.
pub fn fit_to_srgb(image: Image<Oklab>, workers: &Workers) -> Result<Image<LinearSrgb>, Abandoned> {
    image.map(workers, fit_color)
}

/// [`fit_to_srgb`] for one color.
fn fit_color([lightness, a, b]: [f32; 3]) -> [f32; 3] {
    let limited = |srgb: [f32; 3]| srgb.map(|value| value.clamp(0.0, 1.0));
    let unchanged = srgb_from_oklab([lightness, a, b]);
    let range = -ROUNDING..=1.0 + ROUNDING;
    if unchanged.iter().all(|value| range.contains(value)) {
        return limited(unchanged);
    }
    if lightness >= 1.0 {
        return [1.0; 3];
    }
    if lightness <= 0.0 {
        return [0.0; 3];
    }
    let share = strongest_share([lightness, a, b]) as f32;
    // Only rounding is left to limit.
    limited(srgb_from_oklab([lightness, share * a, share * b]))
}

/// The largest share of this color's chroma, from 0 to 1, with which it fits sRGB. Its lightness must be
/// between 0 and 1.
///
/// Going from gray to a strong color, a value can leave the range and come back, most of all near
/// blue. So this starts at the full chroma and goes down from crossing to crossing.
fn strongest_share([lightness, a, b]: [f32; 3]) -> f64 {
    let lightness = f64::from(lightness);
    // How fast each cone root changes with the share.
    let slopes = OKLAB_TO_CONE_ROOTS
        .map(|row| f64::from(row[1]) * f64::from(a) + f64::from(row[2]) * f64::from(b));
    // Red, green and blue are each a cubic in the share. These are its coefficients, constant first.
    let cubics = CONES_TO_SRGB.map(|row| {
        let sum = |power: i32| -> f64 {
            let terms = row.iter().zip(slopes);
            terms
                .map(|(cone, slope)| f64::from(*cone) * slope.powi(power))
                .sum()
        };
        [
            sum(0) * lightness.powi(3),
            sum(1) * 3.0 * lightness.powi(2),
            sum(2) * 3.0 * lightness,
            sum(3),
        ]
    });
    let rounding = f64::from(ROUNDING);
    let mut share = 1.0;
    loop {
        let before = share;
        for cubic in &cubics {
            let value = evaluate(cubic, share);
            if value < -rounding {
                share = last_crossing(cubic, -rounding, share);
            } else if value > 1.0 + rounding {
                share = last_crossing(cubic, 1.0 + rounding, share);
            }
        }
        // Each round that changes the share passes a crossing, of which the cubics have few.
        if share == before {
            return share;
        }
    }
}

/// The value of a cubic, given its coefficients with the constant first.
fn evaluate([c0, c1, c2, c3]: &[f64; 4], at: f64) -> f64 {
    c0 + at * (c1 + at * (c2 + at * c3))
}

/// The last place before `end` where the cubic crosses `bound`, which lies between its values at 0 and at
/// `end`. The place returned is on the near side, where the cubic has not crossed it yet. As an `f32` it is the
/// closest there is.
fn last_crossing(cubic: &[f64; 4], bound: f64, end: f64) -> f64 {
    let above = evaluate(cubic, end) > bound;
    let beyond = |at: f64| (evaluate(cubic, at) > bound) == above;
    // Between the places where its slope is zero, the cubic crosses the bound at most once.
    let [_, c1, c2, c3] = *cubic;
    let root = (c2 * c2 - 3.0 * c1 * c3).max(0.0).sqrt();
    // Written so that it loses no precision when the cubic is nearly flat.
    let q = -(c2 + root.copysign(c2));
    let mut turns = [q / (3.0 * c3), c1 / q].map(|at| if at > 0.0 && at < end { at } else { 0.0 });
    turns.sort_by(|one, other| other.total_cmp(one));
    let mut high = end;
    let mut low = 0.0;
    for turn in turns {
        if beyond(turn) {
            high = turn;
        } else {
            low = turn;
            break;
        }
    }
    // Newton's method most often comes so close to the crossing that little is left to halve. Where it does not, the
    // range only stays larger.
    let mut guess = (low + high) / 2.0;
    for _ in 0..4 {
        let slope = c1 + guess * (2.0 * c2 + guess * 3.0 * c3);
        guess = (guess - (evaluate(cubic, guess) - bound) / slope).clamp(low, high);
    }
    for at in [guess - 1e-9, guess + 1e-9] {
        if at > low && at < high {
            if beyond(at) {
                high = at;
            } else {
                low = at;
            }
        }
    }
    // Halves the range until its ends are the same in the precision of a color.
    loop {
        if low as f32 == high as f32 {
            return low;
        }
        let middle = (low + high) / 2.0;
        if middle <= low || middle >= high {
            return low;
        }
        if beyond(middle) {
            high = middle;
        } else {
            low = middle;
        }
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
///
/// # Errors
///
/// When the work was abandoned.
pub fn encode_srgb(
    image: Image<LinearSrgb>,
    workers: &Workers,
) -> Result<Image<EncodedSrgb>, Abandoned> {
    image.map(workers, |pixel| pixel.map(encode_value))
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
    fn test_from_xyz_to_camera_rejects_implausible_matrices() {
        // It can be inverted, but the camera would hardly tell red from green.
        let similar = [[1.0, 0.0, 0.0], [1.0, 1e-4, 1e-4], [0.0, 1.0, 0.0]];
        for matrix in [
            [[1.0; 3]; 3],
            [[0.0; 3]; 3],
            [[f64::NAN; 3]; 3],
            [[f64::MAX; 3]; 3],
            similar,
        ] {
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
        let image = Image::new(2, vec![[0.5; 3], red]).ok_or("no image")?;
        let converted = colors.to_linear_srgb(image, &Workers::all())?;
        for (pixel, expected) in converted.pixels().iter().zip([[0.5; 3], [1.0, 0.0, 0.0]]) {
            for (value, expected) in pixel.iter().zip(expected) {
                assert!((value - expected).abs() < 1e-5, "{pixel:?}");
            }
        }
        Ok(())
    }

    fn assert_close(actual: [f32; 3], expected: [f32; 3], tolerance: f32) {
        for (value, wanted) in actual.iter().zip(expected) {
            assert!(
                (value - wanted).abs() <= tolerance,
                "{actual:?}, not {expected:?}"
            );
        }
    }

    /// Every combination of these values.
    fn grid(values: &[f32]) -> impl Iterator<Item = [f32; 3]> {
        values.iter().flat_map(move |x| {
            values
                .iter()
                .flat_map(move |y| values.iter().map(move |z| [*x, *y, *z]))
        })
    }

    #[test]
    fn test_oklab_from_srgb_matches_published_colors() {
        for (srgb, oklab) in [
            ([0.0; 3], [0.0; 3]),
            ([1.0; 3], [1.0, 0.0, 0.0]),
            ([1.0, 0.0, 0.0], [0.627_96, 0.224_86, 0.125_85]),
            ([0.0, 1.0, 0.0], [0.866_44, -0.233_89, 0.179_50]),
            ([0.0, 0.0, 1.0], [0.452_01, -0.032_46, -0.311_53]),
        ] {
            assert_close(oklab_from_srgb(srgb), oklab, 2e-5);
        }
    }

    #[test]
    fn test_srgb_from_oklab_gives_back_any_color() {
        for srgb in grid(&[-0.5, -0.01, 0.0, 0.001, 0.2, 1.0, 1.5, 8.0]) {
            let size = srgb
                .iter()
                .fold(1.0_f32, |size, value| size.max(value.abs()));
            assert_close(srgb_from_oklab(oklab_from_srgb(srgb)), srgb, 1e-5 * size);
        }
    }

    #[test]
    fn test_rec_2020_gives_back_any_color_and_holds_all_of_srgb() {
        for srgb in grid(&[-0.5, 0.0, 0.001, 0.2, 1.0, 8.0]) {
            let oklab = oklab_from_srgb(srgb);
            let wide = rec_2020_from_oklab(oklab);
            let size = srgb
                .iter()
                .fold(1.0_f32, |size, value| size.max(value.abs()));
            // By way of light, as Oklab exaggerates what rounding does to values close to 0.
            assert_close(
                srgb_from_oklab(oklab_from_rec_2020(wide)),
                srgb,
                1e-5 * size,
            );
            if srgb.iter().all(|value| (0.0..=1.0).contains(value)) {
                assert!(
                    wide.iter().all(|value| *value > -1e-5),
                    "{srgb:?}: {wide:?}"
                );
            }
        }
        // Red of sRGB, in the published conversion (ITU-R BT.2087).
        let red = rec_2020_from_oklab(oklab_from_srgb([1.0, 0.0, 0.0]));
        assert_close(red, [0.6274, 0.0691, 0.0164], 1e-4);
        assert_close(rec_2020_from_oklab([1.0, 0.0, 0.0]), [1.0; 3], 1e-5);
    }

    #[test]
    fn test_oklab_from_srgb_keeps_gray_neutral() {
        for gray in [0.0, 0.001, 0.18, 1.0, 3.3] {
            let [lightness, a, b] = oklab_from_srgb([gray; 3]);
            assert!((lightness - gray.cbrt()).abs() < 1e-5, "{gray}");
            assert!(a.abs() < 1e-5 && b.abs() < 1e-5, "{gray}: {a}, {b}");
        }
    }

    #[test]
    fn test_fit_color_leaves_srgb_colors_alone() {
        for srgb in grid(&[0.0, 1e-4, 0.01, 0.2, 0.5, 0.9, 0.9999, 1.0]) {
            assert_close(fit_color(oklab_from_srgb(srgb)), srgb, 1e-5);
        }
        // Well inside, so not even rounding may differ.
        let inside = oklab_from_srgb([0.99, 0.01, 0.01]);
        assert_eq!(fit_color(inside), srgb_from_oklab(inside));
    }

    /// Checks that fitting this color keeps its lightness and hue, and the most chroma possible.
    fn check_fit([lightness, a, b]: [f32; 3]) {
        let fits = |srgb: [f32; 3]| srgb.iter().all(|value| (0.0..=1.0).contains(value));
        let fitted = fit_color([lightness, a, b]);
        assert!(fits(fitted), "{fitted:?}");
        let [new_lightness, new_a, new_b] = oklab_from_srgb(fitted);
        let at = format!("({lightness}, {a}, {b}) to ({new_lightness}, {new_a}, {new_b})");
        assert!((new_lightness - lightness).abs() < 1e-3, "{at}");
        let chroma = a.hypot(b);
        // How far the new color is from the line between gray and the old one, and how far along it.
        assert!((new_a * b - new_b * a).abs() / chroma < 1e-3, "{at}");
        let share = (new_a * a + new_b * b) / (chroma * chroma);
        for stronger in (0..=2000).map(|i| i as f32 / 2000.0) {
            if stronger > share + 2e-3 {
                let srgb = srgb_from_oklab([lightness, stronger * a, stronger * b]);
                assert!(!fits(srgb), "{at}: {stronger} of the chroma fits too");
            }
        }
    }

    #[test]
    fn test_fit_color_lowers_only_the_chroma_and_only_as_needed() {
        for lightness in [0.1, 0.3, 0.45, 0.6, 0.8, 0.97] {
            for degrees in (0..360).step_by(5) {
                let (sin, cos) = (degrees as f32).to_radians().sin_cos();
                check_fit([lightness, 0.5 * cos, 0.5 * sin]);
            }
        }
    }

    #[test]
    fn test_fit_color_keeps_the_strongest_chroma_near_blue() {
        // Toward blue, colors leave sRGB and come back before they leave it for good.
        for blue in [0.3, 0.7, 0.9] {
            let [lightness, a, b] = oklab_from_srgb([0.0, 0.0, blue]);
            for change in [0.95, 0.99, 1.0, 1.01, 1.1, 1.5] {
                for turn in [-0.02, -0.001, 0.0, 0.001, 0.02_f32] {
                    let (sin, cos) = turn.sin_cos();
                    let (a, b) = (change * (a * cos - b * sin), change * (a * sin + b * cos));
                    check_fit([lightness, a, b]);
                }
            }
        }
    }

    #[test]
    fn test_last_crossing_is_the_one_that_only_halving_finds() {
        // Each cubic rises from 0 to 1 without turning, steeply or almost flat in places.
        for [c1, c2] in [[1.0, 0.0], [3.0, -3.0], [0.0, 0.0], [1e-6, 0.3], [0.2, 0.8]] {
            let cubic = [0.0, c1, c2, 1.0 - c1 - c2];
            for bound in (1..1000).map(|i| f64::from(i) / 1000.0) {
                let (mut low, mut high) = (0.0, 1.0);
                for _ in 0..200 {
                    let middle: f64 = (low + high) / 2.0;
                    if evaluate(&cubic, middle) > bound {
                        high = middle;
                    } else {
                        low = middle;
                    }
                }
                let found = last_crossing(&cubic, bound, 1.0);
                assert_eq!(found as f32, low as f32, "{cubic:?} at {bound}");
            }
        }
    }

    #[test]
    fn test_fit_color_limits_lightness_to_white_and_black() {
        for color in [[1.0, 0.1, 0.0], [1.3, 0.0, 0.0], [2.0, -0.2, 0.3]] {
            assert_eq!(fit_color(color), [1.0; 3], "{color:?}");
        }
        for color in [[0.0, 0.1, 0.0], [-0.2, 0.0, 0.0]] {
            assert_eq!(fit_color(color), [0.0; 3], "{color:?}");
        }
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
