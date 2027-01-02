//! Making an image smaller, to show it in a window.

use std::ops::Range;

use crate::error::Abandoned;
use crate::image::{ColorSpace, Image, Linear};
use crate::part::Part;
use crate::workers::Workers;

/// The width and height of the largest image with the shape of `image` that fits in `room`, both as width and
/// height. It is never larger than `image`, and at least one pixel wide and high.
pub fn fitted_size(image: (usize, usize), room: (usize, usize)) -> (usize, usize) {
    let share = |room: usize, side: usize| room as f64 / side as f64;
    let scale = share(room.0, image.0).min(share(room.1, image.1)).min(1.0);
    let side = |side: usize, room: usize| {
        let scaled = (side as f64 * scale).round() as usize;
        scaled.min(room).max(1)
    };
    (side(image.0, room.0), side(image.1, room.1))
}

/// The image reduced to this width and height, each at least 1 and at most the image's own. The whole image
/// stays visible, so a different shape stretches it.
///
/// Light is mixed with the Catmull-Rom kernel, widened to cover every pixel that is combined. Next to strong
/// edges, values can go a little beyond those of the image. At the image's own size, nothing changes.
///
/// # Errors
///
/// When the work was abandoned.
pub fn reduce<S: Linear>(
    image: &Image<S>,
    width: usize,
    height: usize,
    workers: &Workers,
) -> Result<Image<S>, Abandoned> {
    let whole = Part::whole((width, height));
    reduce_as(image, |pixel| pixel, (width, height), &whole, workers)
}

/// The image reduced to this width and height, each at least 1 and at most the image's own, by averaging: each pixel
/// gets the mean of the light in its place. Pixels that lie in the place of several count for each by their share.
/// `to_linear` first brings the image into a color space whose light can be mixed.
pub(crate) fn average_as<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    size: (usize, usize),
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    mix(
        image,
        to_linear,
        size,
        &Part::whole(size),
        Mix::average,
        workers,
    )
}

/// This part of the image that [`reduce`] gives, with exactly the same pixels, without calculating the rest. `to_linear`
/// first brings the image into a color space whose light can be mixed, a row at a time.
pub(crate) fn reduce_as<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    size: (usize, usize),
    part: &Part,
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    mix(image, to_linear, size, part, Mix::new, workers)
}

/// This part of the image reduced with the mixes that `mix_for` gives, as [`Mix::new`] does.
fn mix<S: ColorSpace, T: Linear>(
    image: &Image<S>,
    to_linear: impl Fn([f32; 3]) -> [f32; 3] + Sync,
    (width, height): (usize, usize),
    part: &Part,
    mix_for: fn(usize, usize, usize) -> Mix,
    workers: &Workers,
) -> Result<Image<T>, Abandoned> {
    let width = width.clamp(1, image.width());
    let height = height.clamp(1, image.height());
    let whole = Part::whole((width, height));
    let part = part.overlap(&whole).unwrap_or(whole);
    let columns: Vec<Mix> = (part.left..part.right())
        .map(|at| mix_for(at, width, image.width()))
        .collect();
    let rows: Vec<Mix> = (part.top..part.bottom())
        .map(|at| mix_for(at, height, image.height()))
        .collect();
    // Only these rows and columns of the image count.
    let (used_rows, used_columns) = (used(&rows), used(&columns));
    let mut narrowed = vec![[0.0; 3]; part.width * used_rows.len()];
    workers.share_rows(&mut narrowed, part.width, |first, rows| {
        let whole =
            image.pixels()[(used_rows.start + first) * image.width()..].chunks_exact(image.width());
        let mut row = vec![[0.0; 3]; used_columns.len()];
        for (sums, whole) in rows.chunks_exact_mut(part.width).zip(whole) {
            for (linear, pixel) in row.iter_mut().zip(&whole[used_columns.start..]) {
                *linear = to_linear(*pixel);
            }
            for (sum, mix) in sums.iter_mut().zip(&columns) {
                let pixels = &row[mix.first - used_columns.start..];
                for (pixel, weight) in pixels.iter().zip(&mix.weights) {
                    add(sum, pixel, *weight);
                }
            }
        }
    })?;
    let mut pixels = vec![[0.0; 3]; part.width * part.height];
    workers.share_rows(&mut pixels, part.width, |first, sums| {
        for (sums, mix) in sums.chunks_exact_mut(part.width).zip(&rows[first..]) {
            let first = mix.first - used_rows.start;
            let rows = narrowed[first * part.width..].chunks_exact(part.width);
            for (row, weight) in rows.zip(&mix.weights) {
                for (sum, pixel) in sums.iter_mut().zip(row) {
                    add(sum, pixel, *weight);
                }
            }
        }
    })?;
    Ok(Image::from_complete_rows(part.width, pixels))
}

/// The pixels of a line that these mixes, which are in order, take anything from.
fn used(mixes: &[Mix]) -> Range<usize> {
    let start = mixes.first().map_or(0, |mix| mix.first);
    let end = mixes.last().map_or(0, |mix| mix.first + mix.weights.len());
    start..end
}

/// Adds this share of a pixel to a sum.
fn add(sum: &mut [f32; 3], pixel: &[f32; 3], weight: f32) {
    for (sum, value) in sum.iter_mut().zip(pixel) {
        *sum += value * weight;
    }
}

/// Which of a line's pixels make up one pixel of the reduced line.
struct Mix {
    /// The place of the first.
    first: usize,
    /// How much of each, from the first on. Their sum is 1.
    weights: Vec<f32>,
}

impl Mix {
    /// The mix for the pixel `at` of a line reduced from `from` to `to` pixels.
    fn new(at: usize, to: usize, from: usize) -> Self {
        let scale = from as f64 / to as f64;
        // Pixels are squares, so the middle of the first is at 0.5.
        let middle = (at as f64 + 0.5) * scale - 0.5;
        let first = (middle - 2.0 * scale).ceil().max(0.0) as usize;
        let last = ((middle + 2.0 * scale).floor() as usize).min(from - 1);
        let weights = (first..=last)
            .map(|pixel| catmull_rom((pixel as f64 - middle) / scale))
            .collect();
        Self::weighted(first, weights)
    }

    /// The same by averaging.
    fn average(at: usize, to: usize, from: usize) -> Self {
        // In units of 1/to of a pixel, every edge is a whole number.
        let (start, end) = (at * from, (at + 1) * from);
        let first = start / to;
        let last = (end - 1) / to;
        let covered = |pixel: usize| ((pixel + 1) * to).min(end) - (pixel * to).max(start);
        Self::weighted(first, (first..=last).map(|at| covered(at) as f64).collect())
    }

    /// Pixels from `first` on that count in these proportions.
    fn weighted(first: usize, weights: Vec<f64>) -> Self {
        let sum: f64 = weights.iter().sum();
        Self {
            first,
            weights: weights.iter().map(|weight| (weight / sum) as f32).collect(),
        }
    }
}

/// The Catmull-Rom kernel: how much a pixel counts at this distance.
fn catmull_rom(distance: f64) -> f64 {
    let x = distance.abs();
    if x < 1.0 {
        (1.5 * x - 2.5) * x * x + 1.0
    } else if x < 2.0 {
        ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::image::LinearSrgb;

    #[test]
    fn test_fitted_size_keeps_the_shape_and_never_enlarges() {
        for (image, room, expected) in [
            ((6000, 4000), (3000, 3000), (3000, 2000)),
            ((4000, 6000), (3000, 3000), (2000, 3000)),
            ((6000, 4000), (2999, 5000), (2999, 1999)),
            ((60, 40), (3000, 3000), (60, 40)),
            ((60, 40), (60, 40), (60, 40)),
            ((6000, 1), (100, 100), (100, 1)),
            ((60, 40), (0, 0), (1, 1)),
        ] {
            assert_eq!(fitted_size(image, room), expected, "{image:?} in {room:?}");
        }
    }

    #[test]
    fn test_reduce_to_the_same_size_changes_nothing() -> Result<(), Box<dyn Error>> {
        let pixels = (0..35).map(|at| [at as f32, 0.5, -1.0]).collect();
        let image = Image::<LinearSrgb>::new(7, pixels).ok_or("no image")?;
        assert_eq!(reduce(&image, 7, 5, &Workers::all())?, image);
        Ok(())
    }

    #[test]
    fn test_reduce_keeps_an_even_color_and_its_size_up_to_the_edges() -> Result<(), Box<dyn Error>>
    {
        let image =
            Image::<LinearSrgb>::new(31, vec![[0.25, 0.5, 1.0]; 31 * 23]).ok_or("no image")?;
        for (width, height) in [(30, 22), (10, 7), (3, 23), (1, 1)] {
            let reduced = reduce(&image, width, height, &Workers::all())?;
            assert_eq!((reduced.width(), reduced.height()), (width, height));
            for pixel in reduced.pixels() {
                for (value, expected) in pixel.iter().zip([0.25, 0.5, 1.0]) {
                    assert!((value - expected).abs() < 1e-5, "{width} x {height}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_average_as_gives_the_mean_of_each_place() -> Result<(), Box<dyn Error>> {
        let line = |values: &[f32]| values.iter().map(|value| [*value; 3]).collect();
        let whole = Image::<LinearSrgb>::new(5, line(&[1.0, 2.0, 3.0, 4.0, 9.0])).ok_or("none")?;
        let average = |width| -> Result<Image<LinearSrgb>, Abandoned> {
            average_as(&whole, |pixel| pixel, (width, 1), &Workers::all())
        };
        assert_eq!(average(5)?, whole);
        // The third pixel lies half in each place.
        let expected = [(1.0 + 2.0 + 1.5) / 2.5, (1.5 + 4.0 + 9.0) / 2.5];
        for (pixel, expected) in average(2)?.pixels().iter().zip(expected) {
            assert!((pixel[0] - expected).abs() < 1e-5, "{pixel:?}");
        }
        let turned = Image::<LinearSrgb>::new(1, whole.pixels().to_vec()).ok_or("none")?;
        let one: Image<LinearSrgb> = average_as(&turned, |pixel| pixel, (1, 1), &Workers::all())?;
        assert!((one.pixels()[0][0] - 19.0 / 5.0).abs() < 1e-5);
        Ok(())
    }

    #[test]
    fn test_reduce_as_of_a_part_equals_that_part_of_the_whole() -> Result<(), Box<dyn Error>> {
        let workers = Workers::all();
        let pixels = (0..83 * 57)
            .map(|at| [(at * 7919 % 1009) as f32 / 1009.0, at as f32, 0.1])
            .collect();
        let image = Image::<LinearSrgb>::new(83, pixels).ok_or("no image")?;
        for size in [(83, 57), (42, 29), (41, 28), (17, 50), (1, 1)] {
            let whole = reduce(&image, size.0, size.1, &workers)?;
            let (right, bottom) = (size.0 - 1, size.1 - 1);
            let middle = (right / 2, bottom / 2);
            // Each corner, each border and the middle.
            for left in [0, middle.0, right] {
                for top in [0, middle.1, bottom] {
                    let one = Part::whole((1, 1));
                    let part = Part { left, top, ..one }.widened(5, size);
                    let found: Image<LinearSrgb> =
                        reduce_as(&image, |pixel| pixel, size, &part, &workers)?;
                    assert_eq!(found, whole.part(&part, &workers)?, "{size:?}, {part:?}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_reduce_mixes_light_and_keeps_places() -> Result<(), Box<dyn Error>> {
        // Black and white squares of one pixel in the left half, and black in the right.
        let pixels = (0..64 * 64)
            .map(|at| {
                [if at % 64 < 32 && (at / 64 + at) % 2 == 0 {
                    1.0
                } else {
                    0.0
                }; 3]
            })
            .collect();
        let image = Image::<LinearSrgb>::new(64, pixels).ok_or("no image")?;
        let reduced = reduce(&image, 16, 16, &Workers::all())?;
        for row in reduced.pixels().as_chunks::<16>().0 {
            // Half of the light, which is not the middle of sRGB's encoded values.
            assert!((row[4][0] - 0.5).abs() < 0.01, "{:?}", row[4]);
            assert!(row[12][0].abs() < 0.01, "{:?}", row[12]);
        }
        Ok(())
    }
}
