//! The tone curves that photos open with.
//!
//! They are provisional, and were fitted to the X-E3's own JPEGs at a dynamic range of 100% and 200%.

use crate::tone_curve::{CurvePoint, Position};

/// The curves, by rising white. White is the third point of each, where the output reaches 0 stops and
/// the curve is flat.
const STARTING_CURVES: [[CurvePoint; 4]; 2] = [
    starting_curve(
        (-7.90, -12.0),
        [(-7.40, -11.68), (-4.50, -5.45), (-2.75, -1.69)],
        [(-0.58, 0.0), (0.72, 0.0), (1.72, 0.0)],
    ),
    starting_curve(
        (-8.20, -12.0),
        [(-7.33, -12.0), (-4.45, -5.43), (-2.55, -1.10)],
        [(-0.28, 0.0), (1.72, 0.0), (2.72, 0.0)],
    ),
];

/// A starting curve: the handle of its dark end, then its two middle points, each as its left handle, its
/// place and its right handle. All are (input, output).
const fn starting_curve(
    dark: (f32, f32),
    middle: [(f32, f32); 3],
    white: [(f32, f32); 3],
) -> [CurvePoint; 4] {
    const fn position((input, output): (f32, f32)) -> Position {
        Position::new(input, output)
    }
    const fn point([left, at, right]: [(f32, f32); 3]) -> CurvePoint {
        CurvePoint {
            at: position(at),
            left: Some(position(left)),
            right: Some(position(right)),
            split: false,
        }
    }
    [
        CurvePoint {
            at: Position::new(-12.0, -12.0),
            left: None,
            right: Some(position(dark)),
            split: false,
        },
        point(middle),
        point(white),
        CurvePoint {
            at: Position::new(4.0, 0.0),
            left: Some(Position::new(3.0, 0.0)),
            right: None,
            split: false,
        },
    ]
}

/// The points of the curve for a photo whose file can record this many stops above white.
///
/// It is the curve with the highest white that is not above the highlight room, or the first if there is
/// none. They are compared in hundredths of a stop.
pub fn starting_points(highlight_room: f32) -> Vec<CurvePoint> {
    let hundredths = |stops: f32| (stops * 100.0).round();
    let [first, others @ ..] = &STARTING_CURVES;
    let fitting = others
        .iter()
        .rfind(|points| hundredths(points[2].at.input) <= hundredths(highlight_room));
    fitting.unwrap_or(first).to_vec()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::color::srgb_from_oklab;
    use crate::image::{Image, Oklab};
    use crate::tone_curve::ToneCurve;
    use crate::workers::Workers;

    #[test]
    fn test_starting_points_make_valid_curves_with_the_default_settings() {
        for room in [0.72, 1.72] {
            let curve = ToneCurve::new(1, starting_points(room), false, 1.0);
            assert_eq!(curve, Ok(ToneCurve::starting(room)));
        }
    }

    #[test]
    fn test_starting_points_follow_the_highlight_room() {
        for (room, white) in [
            (-1.0, 0.72),
            (0.0, 0.72),
            (0.71, 0.72),
            (0.72, 0.72),
            (0.73, 0.72),
            (1.71, 0.72),
            (1.7151, 1.72),
            (1.72, 1.72),
            (1.73, 1.72),
            (2.72, 1.72),
        ] {
            assert_eq!(starting_points(room)[2].at.input, white, "{room}");
        }
    }

    #[test]
    fn test_starting_curves_give_the_outputs_in_their_table() -> Result<(), Box<dyn Error>> {
        for (room, table) in [
            (
                0.72,
                [(-12.0, -12.0), (-4.50, -5.45), (0.72, 0.0), (4.0, 0.0)],
            ),
            (
                1.72,
                [(-12.0, -12.0), (-4.45, -5.43), (1.72, 0.0), (4.0, 0.0)],
            ),
        ] {
            let pixels = table.map(|(input, _): (f32, f32)| [(input / 3.0).exp2(), 0.0, 0.0]);
            let image: Image<Oklab> = Image::new(4, pixels.to_vec()).ok_or("no image")?;
            let edited = ToneCurve::starting(room).apply(image, &Workers::all())?;
            for (pixel, (_, output)) in edited.pixels().iter().zip(table) {
                let found = 3.0 * pixel[0].log2();
                assert!((found - output).abs() < 1e-5, "{found}, not {output}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_starting_curves_make_their_white_and_all_above_it_white() -> Result<(), Box<dyn Error>>
    {
        for white in [0.72_f32, 1.72] {
            let pixels = [white, white + 0.5, 4.0, 7.0].map(|stops| {
                // With a color, which must fade as the curve levels off.
                [(stops / 3.0).exp2(), 0.1, -0.2]
            });
            let image: Image<Oklab> = Image::new(4, pixels.to_vec()).ok_or("no image")?;
            for pixel in ToneCurve::starting(white)
                .apply(image, &Workers::all())?
                .pixels()
            {
                for value in srgb_from_oklab(*pixel) {
                    assert!((value - 1.0).abs() < 1e-5, "{white}: {value}");
                }
            }
        }
        Ok(())
    }
}
