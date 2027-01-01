//! The pattern of an X-Trans sensor, and which pixels Markesteijn's algorithm mixes at each place in it.
//!
//! The green pixels repeat every 3 rows and columns: a 2x2 block of them, and a lone one with only red and
//! blue at its sides. Every red or blue pixel touches one lone green. The row or column through both is its
//! lone line, and the other its cross line.
//!
//! The pixels and weights are those of the published algorithm, as described in
//! `docs/research/x-trans-demosaicing-method.md`.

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

/// What to mix at one place of the pattern.
#[derive(Debug, Clone, PartialEq)]
pub enum Site {
    /// At a red or blue pixel.
    Colored(Box<Colored>),
    /// At a lone green pixel: for its row and then its column, two pairs of pixels evenly around it. Each
    /// has its distance to either side, and the color that both record.
    Lone([[(isize, usize); 2]; 2]),
    /// At a green pixel in a 2x2 block: for red and blue alike, in each direction.
    Block([Mix<2>; DIRECTIONS]),
}

/// What to mix at a red or blue pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct Colored {
    /// The color it records.
    pub own: usize,
    /// The one of red and blue that it does not record.
    pub other: usize,
    /// The direction along its cross line.
    pub cross: usize,
    /// For each direction, recorded values of green and of its own color, for the first estimate of green.
    pub green: [Mix<5>; DIRECTIONS],
    /// For each direction, green pixels for a later estimate of green. They are not for the cross line.
    pub refined: [Mix<2>; DIRECTIONS],
    /// The green pixels that surround it.
    pub around: [isize; 6],
    /// The distance to either side, on the lone line, of a lone green and a pixel of the other color.
    pub on_lone_line: isize,
    /// The distance to either side, on the cross line, of two pixels of the other color.
    pub on_cross_line: isize,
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

/// Whether this is the layout of an X-Trans sensor.
pub fn is_x_trans(layout: &FilterLayout) -> bool {
    sites(layout, TILE).is_some()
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

    /// The place this far away.
    fn moved(&self, (down, right): Step) -> Self {
        Self {
            row: (self.row + TILE).wrapping_add_signed(down) % TILE,
            column: (self.column + TILE).wrapping_add_signed(right) % TILE,
            ..*self
        }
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
        fits.then(|| {
            Site::Lone([
                [
                    (self.distance(ACROSS), beside),
                    (self.distance(times(ACROSS, 2)), above),
                ],
                [
                    (self.distance(DOWN), above),
                    (self.distance(times(DOWN, 2)), beside),
                ],
            ])
        })
    }

    /// What to mix at a green pixel in a 2x2 block. `None` if this is not one.
    fn block(&self) -> Option<Site> {
        // Along rows and columns, the nearest pixels that are not green are 1 and 2 away.
        let straight = |step| {
            let near = self.toward(step, |place| place.color((0, 0)) != GREEN)?;
            (self.color(times(near, -2)) != GREEN).then(|| self.near_and_far(near))
        };
        // One diagonal has such pixels on both sides. The other runs through the block, and has a lone green
        // at 1 and another at 2.
        let diagonal = |step| {
            if self.color(step) != GREEN && self.color(times(step, -1)) != GREEN {
                return Some(self.mix(step, [(-1, 0.5), (1, 0.5)]));
            }
            let is_lone =
                |place: &Place<'_>| place.color((0, 0)) == GREEN && place.lone().is_some();
            let near = self.toward(step, is_lone)?;
            is_lone(&self.moved(times(near, -2))).then(|| self.near_and_far(near))
        };
        Some(Site::Block([
            straight(ACROSS)?,
            straight(DOWN)?,
            diagonal(FALLING)?,
            diagonal(RISING)?,
        ]))
    }

    /// What to mix at a pixel that records `own`, which is red or blue. `None` if its surroundings are not
    /// those of an X-Trans sensor.
    fn colored(&self, own: usize) -> Option<Site> {
        let other = RED + BLUE - own;
        let is_green = |place: &Place<'_>| place.color((0, 0)) == GREEN;
        // The cross line has two greens on both sides. On the lone line, the pixel opposite the lone green
        // has the other color.
        let lone_along_rows = !self.has(GREEN, ACROSS, &[-1, 1]);
        let (lone_line, cross_line, cross) = if lone_along_rows {
            (ACROSS, DOWN, 1)
        } else {
            (DOWN, ACROSS, 0)
        };
        let lone = self.toward(lone_line, is_green)?;
        // Along each diagonal there is green next to it on one side, and 2 away on the other.
        let falling = self.toward(FALLING, is_green)?;
        let rising = self.toward(RISING, is_green)?;
        let fits = self.has(own, lone, &[2])
            && self.has(GREEN, lone, &[-2])
            && self.has(other, lone, &[-1])
            && self.has(GREEN, cross_line, &[-2, -1, 1, 2])
            && self.has(other, cross_line, &[-3, 3])
            && [falling, rising]
                .into_iter()
                .all(|green| self.has(own, green, &[-3, 3]) && self.has(GREEN, green, &[-2]));
        if !fits {
            return None;
        }

        let on_cross = self.weigh(
            cross_line,
            [(-1, 174), (1, 174), (-2, -46), (2, -46), (0, 0)],
        );
        let on_lone = self.weigh(lone, [(1, 223), (-2, 33), (0, 92), (2, -92), (0, 0)]);
        let [on_falling, on_rising] = [falling, rising]
            .map(|green| self.weigh(green, [(1, 164), (-2, 92), (0, 66), (-3, -33), (3, -33)]));
        let (row, column) = if lone_along_rows {
            (on_lone, on_cross)
        } else {
            (on_cross, on_lone)
        };
        let refined = [lone, lone, falling, rising].map(|green| self.near_and_far(green));
        let around = [
            lone,
            times(lone, -2),
            cross_line,
            times(cross_line, -1),
            falling,
            rising,
        ];
        Some(Site::Colored(Box::new(Colored {
            own,
            other,
            cross,
            green: [row, column, on_falling, on_rising],
            refined,
            around: around.map(|step| self.distance(step)),
            on_lone_line: self.distance(lone_line),
            on_cross_line: self.distance(times(cross_line, 3)),
        })))
    }

    /// A mix of the pixels at these multiples of a step, with weights in 256ths.
    fn weigh(&self, step: Step, parts: [(isize, i16); 5]) -> Mix<5> {
        self.mix(
            step,
            parts.map(|(count, weight)| (count, f32::from(weight) / 256.0)),
        )
    }

    /// The step, or the same one backward, whichever leads to a place that `fits`. `None` if both or neither
    /// do.
    fn toward(&self, step: Step, fits: impl Fn(&Place<'_>) -> bool) -> Option<Step> {
        let back = times(step, -1);
        match (fits(&self.moved(step)), fits(&self.moved(back))) {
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

    /// The rows and columns to a pixel this far away.
    fn step(distance: isize) -> Step {
        let down = (distance + 50).div_euclid(100);
        (down, distance - 100 * down)
    }

    #[test]
    fn test_sites_has_the_published_mixes() -> Result<(), Box<dyn Error>> {
        let sites = sites(&x_trans()?, 100).ok_or("not X-Trans")?;
        // Red, with its lone green at its left.
        let Site::Colored(red) = &sites[0] else {
            return Err("not colored".into());
        };
        let parts = |mix: Mix<5>| mix.map(|(distance, weight)| (distance, weight * 256.0));
        assert_eq!((red.own, red.other, red.cross), (RED, BLUE, 1));
        assert_eq!(
            red.green.map(parts),
            [
                [(-1, 223.0), (2, 33.0), (0, 92.0), (-2, -92.0), (0, 0.0)],
                [
                    (-100, 174.0),
                    (100, 174.0),
                    (-200, -46.0),
                    (200, -46.0),
                    (0, 0.0)
                ],
                [
                    (101, 164.0),
                    (-202, 92.0),
                    (0, 66.0),
                    (-303, -33.0),
                    (303, -33.0)
                ],
                [
                    (-99, 164.0),
                    (198, 92.0),
                    (0, 66.0),
                    (297, -33.0),
                    (-297, -33.0)
                ],
            ]
        );
        let (near, far) = (2.0 / 3.0, 1.0 / 3.0);
        assert_eq!(red.refined[0], [(-1, near), (2, far)]);
        assert_eq!(red.refined[2], [(101, near), (-202, far)]);
        assert_eq!(red.refined[3], [(-99, near), (198, far)]);
        let mut around = red.around;
        around.sort_unstable();
        assert_eq!(around, [-100, -99, -1, 2, 100, 101]);
        assert_eq!((red.on_lone_line, red.on_cross_line), (1, 300));
        // A lone green with blue at its sides.
        assert_eq!(
            sites[2],
            Site::Lone([[(1, BLUE), (2, RED)], [(100, RED), (200, BLUE)]])
        );
        // The top left of a block.
        assert_eq!(
            sites[6],
            Site::Block([
                [(-1, near), (2, far)],
                [(-100, near), (200, far)],
                [(-101, near), (202, far)],
                [(-99, 0.5), (99, 0.5)],
            ])
        );
        Ok(())
    }

    #[test]
    fn test_sites_mixes_the_right_colors_everywhere() -> Result<(), Box<dyn Error>> {
        let layout = x_trans()?;
        let sites = sites(&layout, 100).ok_or("not X-Trans")?;
        for (at, site) in sites.iter().enumerate() {
            let color = |distance: isize| {
                let (down, right) = step(distance);
                let row = (at / TILE + TILE).wrapping_add_signed(down);
                layout.color(row, (at % TILE + TILE).wrapping_add_signed(right)) as usize
            };
            let sum = |mix: &[(isize, f32)]| mix.iter().map(|(_, weight)| weight).sum::<f32>();
            match site {
                Site::Colored(site) => {
                    for mix in site.green {
                        let (greens, own): (Vec<_>, Vec<_>) = mix
                            .into_iter()
                            .partition(|(distance, _)| color(*distance) == GREEN);
                        assert_eq!((sum(&greens), sum(&own)), (1.0, 0.0), "{at}");
                        assert!(own.iter().all(|(distance, _)| color(*distance) == site.own));
                    }
                    assert!(site.around.iter().all(|distance| color(*distance) == GREEN));
                    for side in [-1, 1] {
                        assert_eq!(color(side * site.on_cross_line), site.other, "{at}");
                    }
                    let mut ends = [-1, 1].map(|side| color(side * site.on_lone_line));
                    ends.sort_unstable_by_key(|color| *color == GREEN);
                    assert_eq!(ends, [site.other, GREEN], "{at}");
                }
                Site::Lone(lines) => {
                    for (distance, recorded) in lines.iter().flatten() {
                        assert_eq!([color(-distance), color(*distance)], [*recorded; 2], "{at}");
                    }
                }
                Site::Block(mixes) => {
                    for mix in mixes {
                        assert!((sum(mix) - 1.0).abs() < 1e-6, "{at}");
                    }
                }
            }
        }
        Ok(())
    }
}
