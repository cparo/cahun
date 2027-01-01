//! The pattern of an X-Trans sensor, and which pixels Markesteijn's algorithm mixes at each place in it.
//!
//! The green pixels repeat every 3 rows and columns: a 2x2 block of them, and a lone one with only red and
//! blue at its sides. So every line through a red or blue pixel has green on both sides, at most 2 away.
//!
//! The weights are worked out from the pattern. Those of each mix give the exact value wherever light
//! changes evenly along the line, and the colors differ by a fixed amount.

use crate::sensor::{FilterColor, FilterLayout, TILE};

/// How many directions are tried: along the rows, along the columns, and along both diagonals.
pub const DIRECTIONS: usize = 4;

/// How far the pixels in a mix can be from the one it is for, in rows and columns.
pub const REACH: usize = 3;

/// This many rows down and columns to the right.
type Step = (isize, isize);

/// One step along each direction.
pub const STEPS: [Step; DIRECTIONS] = [ACROSS, DOWN, FALLING, RISING];

const ACROSS: Step = (0, 1);
const DOWN: Step = (1, 0);
const FALLING: Step = (1, 1);
const RISING: Step = (1, -1);

/// Red's place in a color.
pub const RED: usize = FilterColor::Red as usize;

/// Green's place in a color.
const GREEN: usize = FilterColor::Green as usize;

/// Blue's place in a color.
const BLUE: usize = FilterColor::Blue as usize;

/// Pixels to add up. Each has its distance, in an image stored row by row, and its weight.
pub type Mix<const N: usize> = [(isize, f32); N];

/// What to mix at one place of the pattern, for each direction.
#[derive(Debug, Clone, PartialEq)]
pub enum Site {
    /// At a red or blue pixel.
    Colored(Box<Colored>),
    /// At a green pixel with no green at its sides: for red, then for blue.
    Lone([[Mix<2>; 2]; DIRECTIONS]),
    /// At a green pixel in a 2x2 block: for red and blue alike.
    Block([Mix<2>; DIRECTIONS]),
}

/// What to mix at a red or blue pixel, for each direction.
#[derive(Debug, Clone, PartialEq)]
pub struct Colored {
    /// The color it records.
    pub own: usize,
    /// The one of red and blue that it does not record.
    pub other: usize,
    /// Recorded values of green, and of its own color, for the first estimate of green.
    pub green: [Mix<5>; DIRECTIONS],
    /// The green pixels that surround it.
    pub around: [isize; 6],
    /// Pixels that record the other color.
    pub others: [Mix<2>; DIRECTIONS],
    /// Green pixels, for a better estimate of green once their own missing colors are known.
    pub refined: [Mix<2>; DIRECTIONS],
}

/// What to mix at every place of the sensor's tile, in images whose rows are `stride` pixels apart.
/// `None` if the layout is not that of an X-Trans sensor.
pub fn sites(layout: &FilterLayout, stride: usize) -> Option<Vec<Site>> {
    let places = (0..TILE * TILE).map(|at| Place {
        layout,
        row: at / TILE,
        column: at % TILE,
        stride: stride as isize,
    });
    places
        .map(|place| match place.color((0, 0)) {
            GREEN => place.lone().or_else(|| place.block()),
            own => place.colored(own),
        })
        .collect()
}

/// One place of the sensor's tile.
struct Place<'a> {
    layout: &'a FilterLayout,
    row: usize,
    column: usize,
    /// How far apart the rows of the image are.
    stride: isize,
}

impl Place<'_> {
    /// The color recorded this far away, at most a tile.
    fn color(&self, (down, right): Step) -> usize {
        // One tile further on, so that no position is below zero.
        let row = (self.row + TILE).wrapping_add_signed(down);
        let column = (self.column + TILE).wrapping_add_signed(right);
        self.layout.color(row, column) as usize
    }

    /// Whether this color is recorded at each of these multiples of a step.
    fn has(&self, color: usize, step: Step, counts: &[isize]) -> bool {
        let mut counts = counts.iter();
        counts.all(|count| self.color(times(step, *count)) == color)
    }

    /// How far a pixel is in the image.
    fn distance(&self, (down, right): Step) -> isize {
        down * self.stride + right
    }

    /// A mix of the pixels at these multiples of a step, with their weights.
    fn mix<const N: usize>(&self, step: Step, parts: [(isize, f32); N]) -> Mix<N> {
        parts.map(|(count, weight)| (self.distance(times(step, count)), weight))
    }

    /// An even mix of the two pixels this many steps away.
    fn halves(&self, step: Step, count: isize) -> Mix<2> {
        self.mix(step, [(-count, 0.5), (count, 0.5)])
    }

    /// What to mix at a lone green pixel. `None` if this is not one.
    fn lone(&self) -> Option<Site> {
        // One color is at its left and right, and 2 above and below. The other is the other way round.
        let beside = self.color(ACROSS);
        let above = self.color(DOWN);
        let fits = beside != GREEN
            && above != GREEN
            && beside != above
            && self.has(beside, ACROSS, &[-1])
            && self.has(beside, DOWN, &[-2, 2])
            && self.has(above, DOWN, &[-1])
            && self.has(above, ACROSS, &[-2, 2]);
        // Red, then blue.
        let in_order = |for_beside, for_above| {
            if beside == RED {
                [for_beside, for_above]
            } else {
                [for_above, for_beside]
            }
        };
        // Its diagonals hold only green, so they take the closest pixels, which lie evenly around it.
        let closest = in_order(self.halves(ACROSS, 1), self.halves(DOWN, 1));
        fits.then_some(Site::Lone([
            in_order(self.halves(ACROSS, 1), self.halves(ACROSS, 2)),
            in_order(self.halves(DOWN, 2), self.halves(DOWN, 1)),
            closest,
            closest,
        ]))
    }

    /// What to mix at a green pixel in a 2x2 block. `None` if this is not one.
    fn block(&self) -> Option<Site> {
        // Along rows and columns, the nearest pixels that are not green are 1 and 2 away.
        let straight = |step| {
            let near = self.toward(step, |color| color != GREEN)?;
            (self.has(GREEN, near, &[-1]) && self.color(times(near, -2)) != GREEN)
                .then(|| self.near_and_far(near))
        };
        // One diagonal has such pixels on both sides. The other holds only green, so it takes the same
        // ones, which lie evenly across it.
        let diagonal = [FALLING, RISING]
            .into_iter()
            .find(|step| self.color(*step) != GREEN && self.color(times(*step, -1)) != GREEN)?;
        let diagonal = self.halves(diagonal, 1);
        Some(Site::Block([
            straight(ACROSS)?,
            straight(DOWN)?,
            diagonal,
            diagonal,
        ]))
    }

    /// What to mix at a pixel that records `own`, which is red or blue. `None` if its surroundings are not
    /// those of an X-Trans sensor.
    fn colored(&self, own: usize) -> Option<Site> {
        let other = RED + BLUE - own;
        // Along one line there is green on both sides, twice. Along the other, a lone green is next to
        // it, toward its own color, and the other color is on the opposite side.
        let along_rows = !self.has(GREEN, ACROSS, &[-1, 1]);
        let (uneven, even) = if along_rows {
            (ACROSS, DOWN)
        } else {
            (DOWN, ACROSS)
        };
        let lone = self.toward(uneven, |color| color == GREEN)?;
        // Along each diagonal there is green next to it on one side, and 2 away on the other.
        let falling = self.toward(FALLING, |color| color == GREEN)?;
        let rising = self.toward(RISING, |color| color == GREEN)?;
        let fits = self.has(own, lone, &[2])
            && self.has(GREEN, lone, &[-2])
            && self.has(other, lone, &[-3, -1, 3])
            && self.has(GREEN, even, &[-2, -1, 1, 2])
            && self.has(other, even, &[-3, 3])
            && [falling, rising].into_iter().all(|green| {
                self.has(own, green, &[-3, 3])
                    && self.has(GREEN, green, &[-2])
                    && self.has(other, green, &[-1, 2])
            });
        if !fits {
            return None;
        }

        // The two greens of a diagonal, corrected by how the pixel's own color bends along it.
        let green_along = |green| {
            let bend = [(0, 2.0 / 9.0), (-3, -1.0 / 9.0), (3, -1.0 / 9.0)];
            let [here, before, after] = bend;
            self.mix(
                green,
                [(1, 2.0 / 3.0), (-2, 1.0 / 3.0), here, before, after],
            )
        };
        // The same for the lone green's line. The pixel's own color is near on one side only.
        let green_uneven = self.mix(
            lone,
            [
                (1, 8.0 / 9.0),
                (-2, 1.0 / 9.0),
                (0, 1.0 / 3.0),
                (2, -1.0 / 3.0),
                (0, 0.0),
            ],
        );
        // The cubic curve through four greens.
        let (near, far) = (2.0 / 3.0, -1.0 / 6.0);
        let green_even = self.mix(even, [(-1, near), (1, near), (-2, far), (2, far), (0, 0.0)]);
        let others_along = |green| self.mix(green, [(-1, 2.0 / 3.0), (2, 1.0 / 3.0)]);
        let around = [
            lone,
            times(lone, -2),
            even,
            times(even, -1),
            falling,
            rising,
        ];
        Some(Site::Colored(Box::new(Colored {
            own,
            other,
            green: in_order(
                along_rows,
                [green_uneven, green_even],
                [falling, rising].map(green_along),
            ),
            around: around.map(|step| self.distance(step)),
            others: in_order(
                along_rows,
                [
                    self.mix(lone, [(-1, 0.75), (3, 0.25)]),
                    self.halves(even, 3),
                ],
                [falling, rising].map(others_along),
            ),
            refined: in_order(
                along_rows,
                [self.near_and_far(lone), self.halves(even, 1)],
                [falling, rising].map(|green| self.near_and_far(green)),
            ),
        })))
    }

    /// The step, or the same one backward, whichever leads to a color that `fits`. `None` if both or neither
    /// do.
    fn toward(&self, step: Step, fits: impl Fn(usize) -> bool) -> Option<Step> {
        let back = times(step, -1);
        match (fits(self.color(step)), fits(self.color(back))) {
            (true, false) => Some(step),
            (false, true) => Some(back),
            _ => None,
        }
    }

    /// A mix of the pixel one step ahead and the one two steps behind, by how close they are.
    fn near_and_far(&self, step: Step) -> Mix<2> {
        self.mix(step, [(1, 2.0 / 3.0), (-2, 1.0 / 3.0)])
    }
}

/// Puts what belongs to the uneven line, the even line and the diagonals of a red or blue pixel in the order
/// of [`STEPS`].
fn in_order<T>(along_rows: bool, [uneven, even]: [T; 2], [falling, rising]: [T; 2]) -> [T; 4] {
    if along_rows {
        [uneven, even, falling, rising]
    } else {
        [even, uneven, falling, rising]
    }
}

/// This many of a step.
fn times((down, right): Step, count: isize) -> Step {
    (down * count, right * count)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::sensor::tests::x_trans;

    /// An X-Trans layout that starts at this row and column of the usual one.
    fn shifted(down: usize, right: usize) -> Result<FilterLayout, Box<dyn Error>> {
        let layout = x_trans()?;
        let color = |row, column| layout.color(row + down, column + right);
        let tile = std::array::from_fn(|row| std::array::from_fn(|column| color(row, column)));
        Ok(FilterLayout::new(tile)?)
    }

    /// What a mix gives in an image with this value at each distance from the pixel it is for.
    fn apply<const N: usize>(
        mix: Mix<N>,
        stride: isize,
        value: impl Fn(isize, isize) -> f32,
    ) -> f32 {
        let values = mix.map(|(distance, weight)| {
            let down = (distance + stride / 2).div_euclid(stride);
            weight * value(down, distance - down * stride)
        });
        values.iter().sum()
    }

    #[test]
    fn test_sites_accepts_x_trans_wherever_it_starts_and_nothing_else() -> Result<(), Box<dyn Error>>
    {
        for at in 0..TILE * TILE {
            assert!(
                sites(&shifted(at / TILE, at % TILE)?, 100).is_some(),
                "{at}"
            );
        }
        // Every 3x3 block has every color here too.
        let colors = [FilterColor::Red, FilterColor::Green, FilterColor::Blue];
        let diagonal = std::array::from_fn(|r| std::array::from_fn(|c| colors[(r + c) % 3]));
        assert!(sites(&FilterLayout::new(diagonal)?, 100).is_none());
        // The first red and blue pixels swapped.
        let layout = x_trans()?;
        let swapped = std::array::from_fn(|row| {
            std::array::from_fn(|column| match (row, column) {
                (0, 0) => FilterColor::Blue,
                (0, 1) => FilterColor::Red,
                _ => layout.color(row, column),
            })
        });
        assert!(sites(&FilterLayout::new(swapped)?, 100).is_none());
        Ok(())
    }

    #[test]
    fn test_sites_mixes_are_exact_for_light_that_changes_evenly() -> Result<(), Box<dyn Error>> {
        const STRIDE: isize = 100;
        let layout = x_trans()?;
        let sites = sites(&layout, STRIDE as usize).ok_or("not X-Trans")?;
        for (at, site) in sites.iter().enumerate() {
            let color = |down: isize, right: isize| {
                let row = (at / TILE + TILE).wrapping_add_signed(down);
                layout.color(row, (at % TILE + TILE).wrapping_add_signed(right)) as usize
            };
            for (direction, (down, right)) in STEPS.into_iter().enumerate() {
                // How far along the direction a pixel is. Those beside the line are level with this one.
                let along = |r: isize, c: isize| {
                    (r * down + c * right) as f32 / (down * down + right * right) as f32
                };
                let slope = |r, c| 0.5 + 0.1 * along(r, c);
                let close = |found: f32, expected: f32| (found - expected).abs() < 1e-6;
                match site {
                    Site::Colored(site) => {
                        // A parabola, with each color off by its own amount.
                        let bent = |r, c| {
                            let x = along(r, c);
                            0.5 + 0.1 * x
                                + 0.03 * x * x
                                + if color(r, c) == GREEN { 0.0 } else { 0.2 }
                        };
                        assert!(
                            close(apply(site.green[direction], STRIDE, bent), 0.5),
                            "{at}"
                        );
                        for mix in [site.others[direction], site.refined[direction]] {
                            assert!(close(apply(mix, STRIDE, slope), 0.5), "{at}");
                        }
                        for (distance, _) in site.others[direction] {
                            let row = (distance + STRIDE / 2).div_euclid(STRIDE);
                            assert_eq!(color(row, distance - row * STRIDE), site.other);
                        }
                    }
                    Site::Lone(mixes) => {
                        for (mix, wanted) in mixes[direction].into_iter().zip([RED, BLUE]) {
                            assert!(close(apply(mix, STRIDE, slope), 0.5), "{at}");
                            for (distance, _) in mix {
                                let row = (distance + STRIDE / 2).div_euclid(STRIDE);
                                assert_eq!(color(row, distance - row * STRIDE), wanted);
                            }
                        }
                    }
                    Site::Block(mixes) => {
                        assert!(close(apply(mixes[direction], STRIDE, slope), 0.5), "{at}");
                    }
                }
            }
        }
        Ok(())
    }
}
