//! Demosaicing: finding the two colors that each pixel did not record.

use crate::sensor::{Crop, FilterLayout, TILE};

/// How far from a pixel the average reaches, in rows and columns.
const REACH: isize = 2;

/// A pixel near the one being worked on.
struct Neighbor {
    down: isize,
    right: isize,
    /// Its share in the average, before dividing by the sum of the shares.
    weight: f32,
}

/// Finds each missing color as the average of the pixels that recorded it in the surrounding 5x5
/// block, weighted by 1 / distance². The color a pixel recorded is kept as it is.
///
/// `mosaic` holds the balanced values of the `crop` only, row by row.
pub fn average_same_color(mosaic: &[f32], crop: Crop, layout: &FilterLayout) -> Vec<[f32; 3]> {
    let tile = neighbors(layout);
    let (width, height) = (crop.width as isize, crop.height as isize);
    let mut pixels = Vec::with_capacity(mosaic.len());
    for row in 0..height {
        for column in 0..width {
            let sensor_row = (crop.top + row as usize) % TILE;
            let sensor_column = (crop.left + column as usize) % TILE;
            let colors = &tile[sensor_row * TILE + sensor_column];
            pixels.push([0, 1, 2].map(|color| {
                let (mut sum, mut weights) = (0.0, 0.0);
                for near in &colors[color] {
                    let (r, c) = (row + near.down, column + near.right);
                    if (0..height).contains(&r) && (0..width).contains(&c) {
                        sum += near.weight * mosaic[(r * width + c) as usize];
                        weights += near.weight;
                    }
                }
                // Never zero: every 3x3 block has every color, and the crop is no smaller.
                sum / weights
            }));
        }
    }
    pixels
}

/// For each pixel of the layout's tile, the pixels to average for red, green and blue.
fn neighbors(layout: &FilterLayout) -> Vec<[Vec<Neighbor>; 3]> {
    (0..TILE * TILE)
        .map(|at| {
            let mut colors = [const { Vec::new() }; 3];
            // One tile further on, so that no position is below zero.
            let (row, column) = (at / TILE + TILE, at % TILE + TILE);
            let own = layout.color(row, column) as usize;
            for down in -REACH..=REACH {
                for right in -REACH..=REACH {
                    let near_row = row.wrapping_add_signed(down);
                    let color = layout.color(near_row, column.wrapping_add_signed(right)) as usize;
                    let distance_squared = down * down + right * right;
                    if color != own {
                        colors[color].push(Neighbor {
                            down,
                            right,
                            weight: 1.0 / distance_squared as f32,
                        });
                    }
                }
            }
            colors[own].push(Neighbor {
                down: 0,
                right: 0,
                weight: 1.0,
            });
            colors
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::sensor::tests::x_trans;

    const CROP: Crop = Crop {
        top: 4,
        left: 4,
        width: 9,
        height: 8,
    };

    fn mosaic(value: impl Fn(usize, usize) -> f32) -> Vec<f32> {
        (0..CROP.width * CROP.height)
            .map(|at| value(at / CROP.width, at % CROP.width))
            .collect()
    }

    #[test]
    fn test_average_same_color_keeps_flat_colors_up_to_the_edges() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let flat = [0.25, 0.5, 2.0];
        let mosaic = mosaic(|r, c| flat[layout.color(CROP.top + r, CROP.left + c) as usize]);
        for pixel in average_same_color(&mosaic, CROP, &layout) {
            for (value, expected) in pixel.iter().zip(flat) {
                assert!((value - expected).abs() < 1e-6, "{pixel:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn test_average_same_color_weights_by_distance() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        // The pixel in the crop's row 2, column 2 is the sensor's (6, 6), which records red. Of the
        // greens around it, only the one at (6, 8), two columns away, is lit here.
        let mosaic = mosaic(|r, c| if (r, c) == (2, 4) { 1.0 } else { 0.0 });
        let pixels = average_same_color(&mosaic, CROP, &layout);
        let mut weights = 0.0;
        for down in -2_isize..=2 {
            for right in -2_isize..=2 {
                let row = 6_usize.wrapping_add_signed(down);
                let column = 6_usize.wrapping_add_signed(right);
                if layout.color(row, column) as usize == 1 {
                    weights += 1.0 / (down * down + right * right) as f32;
                }
            }
        }
        let [red, green, blue] = pixels[2 * CROP.width + 2];
        assert_eq!((red, blue), (0.0, 0.0));
        assert!((green - 0.25 / weights).abs() < 1e-6, "{green}");
        Ok(())
    }
}
