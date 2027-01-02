//! A rectangle of an image's pixels.

use crate::sensor::Turn;

/// A part of an image, in whole pixels. It has at least one pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    /// How many columns of the image are left of it.
    pub left: usize,
    /// How many rows of the image are above it.
    pub top: usize,
    /// The number of pixels in a row.
    pub width: usize,
    /// The number of rows.
    pub height: usize,
}

impl Part {
    /// The whole of an image of this width and height.
    pub fn whole((width, height): (usize, usize)) -> Self {
        Self {
            left: 0,
            top: 0,
            width,
            height,
        }
    }

    /// Its width and height.
    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// The column after its last.
    pub fn right(&self) -> usize {
        self.left + self.width
    }

    /// The row after its last.
    pub fn bottom(&self) -> usize {
        self.top + self.height
    }

    /// Its four corners, one after the other around it, as places in the image.
    pub fn corners(&self) -> [[f64; 2]; 4] {
        let (left, right) = (self.left as f64, self.right() as f64);
        let (top, bottom) = (self.top as f64, self.bottom() as f64);
        [[left, top], [right, top], [right, bottom], [left, bottom]]
    }

    /// Whether all of `other` lies in it.
    pub fn holds(&self, other: &Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right() >= other.right()
            && self.bottom() >= other.bottom()
    }

    /// What lies in both. `None` if nothing does.
    pub fn overlap(&self, other: &Self) -> Option<Self> {
        let (left, top) = (self.left.max(other.left), self.top.max(other.top));
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        (left < right && top < bottom).then(|| Self {
            left,
            top,
            width: right - left,
            height: bottom - top,
        })
    }

    /// The smallest part that holds both.
    pub(crate) fn joined(&self, other: &Self) -> Self {
        let (left, top) = (self.left.min(other.left), self.top.min(other.top));
        Self {
            left,
            top,
            width: self.right().max(other.right()) - left,
            height: self.bottom().max(other.bottom()) - top,
        }
    }

    /// The same place in the image once that has the size `to` and not `from`, both as width and height: the smallest
    /// part that shows all of it.
    pub fn resized(&self, from: (usize, usize), to: (usize, usize)) -> Self {
        let line = |start: usize, end: usize, from: usize, to: usize| {
            let start = (start * to / from).min(to - 1);
            let end = (end * to).div_ceil(from).clamp(start + 1, to);
            (start, end - start)
        };
        let (left, width) = line(self.left, self.right(), from.0, to.0);
        let (top, height) = line(self.top, self.bottom(), from.1, to.1);
        Self {
            left,
            top,
            width,
            height,
        }
    }

    /// The part with this many pixels more on each side, as far as an image of this width and height has them.
    pub(crate) fn widened(&self, margin: usize, (width, height): (usize, usize)) -> Self {
        let left = self.left.saturating_sub(margin);
        let top = self.top.saturating_sub(margin);
        Self {
            left,
            top,
            width: (self.right() + margin).min(width) - left,
            height: (self.bottom() + margin).min(height) - top,
        }
    }

    /// The size that an image had before it was turned to this one, and where this part of it was then.
    pub(crate) fn before_turn(
        &self,
        turn: Turn,
        (width, height): (usize, usize),
    ) -> ((usize, usize), Self) {
        let from_right = width - self.right();
        let from_bottom = height - self.bottom();
        let turned = |left, top| Self {
            left,
            top,
            width: self.height,
            height: self.width,
        };
        match turn {
            Turn::None => ((width, height), *self),
            Turn::Half => {
                let part = Self {
                    left: from_right,
                    top: from_bottom,
                    ..*self
                };
                ((width, height), part)
            }
            Turn::Clockwise => ((height, width), turned(self.top, from_right)),
            Turn::Counterclockwise => ((height, width), turned(from_bottom, self.left)),
        }
    }

    /// The part that starts this many columns and rows further on.
    pub fn moved(&self, (columns, rows): (usize, usize)) -> Self {
        Self {
            left: self.left + columns,
            top: self.top + rows,
            ..*self
        }
    }

    /// Where it is in `holder`, which holds it.
    pub fn within(&self, holder: &Self) -> Self {
        Self {
            left: self.left - holder.left,
            top: self.top - holder.top,
            ..*self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(left: usize, top: usize, width: usize, height: usize) -> Part {
        Part {
            left,
            top,
            width,
            height,
        }
    }

    #[test]
    fn test_widened_stops_at_the_image_s_borders() {
        let size = (100, 50);
        assert_eq!(part(20, 20, 10, 5).widened(7, size), part(13, 13, 24, 19));
        assert_eq!(part(3, 0, 10, 5).widened(7, size), part(0, 0, 20, 12));
        assert_eq!(part(90, 40, 10, 9).widened(7, size), part(83, 33, 17, 17));
        assert_eq!(part(50, 25, 1, 1).widened(999, size), Part::whole(size));
    }

    #[test]
    fn test_overlap_is_what_both_hold() {
        let one = part(10, 10, 10, 10);
        assert_eq!(one.overlap(&part(15, 5, 50, 10)), Some(part(15, 10, 5, 5)));
        assert_eq!(one.overlap(&part(20, 10, 5, 5)), None);
        assert!(one.holds(&part(12, 10, 8, 10)) && !one.holds(&part(12, 10, 9, 10)));
        assert_eq!(part(12, 11, 3, 4).within(&one), part(2, 1, 3, 4));
        assert_eq!(one.joined(&part(15, 5, 50, 10)), part(10, 5, 55, 15));
        assert_eq!(one.joined(&part(12, 12, 2, 2)), one);
    }

    #[test]
    fn test_resized_shows_all_of_the_part() {
        let (full, half) = ((101, 60), (51, 30));
        assert_eq!(part(3, 3, 4, 4).resized(full, half), part(1, 1, 3, 3));
        assert_eq!(Part::whole(full).resized(full, half), Part::whole(half));
        assert_eq!(
            part(1, 1, 3, 3).resized((50, 30), (100, 60)),
            part(2, 2, 6, 6)
        );
        assert_eq!(part(99, 59, 2, 1).resized(full, (1, 1)), part(0, 0, 1, 1));
    }
}
