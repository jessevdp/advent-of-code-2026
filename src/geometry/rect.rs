use std::ops::Range;

use super::{Point, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rect {
    origin: Point,
    size: Size,
}

impl Rect {
    pub fn from_origin_and_size(origin: Point, size: Size) -> Self {
        Self { origin, size }
    }

    pub fn from_ranges(x_range: Range<isize>, y_range: Range<isize>) -> Self {
        assert!(
            x_range.start <= x_range.end,
            "reversed x range: {x_range:?}"
        );
        assert!(
            y_range.start <= y_range.end,
            "reversed y range: {y_range:?}"
        );

        Self {
            origin: Point {
                x: x_range.start,
                y: y_range.start,
            },
            size: Size {
                width: x_range.end.abs_diff(x_range.start),
                height: y_range.end.abs_diff(y_range.start),
            },
        }
    }

    pub fn origin(&self) -> Point {
        self.origin
    }

    pub fn x_range(&self) -> Range<isize> {
        self.origin.x..(self.origin.x + self.width() as isize)
    }

    pub fn y_range(&self) -> Range<isize> {
        self.origin.y..(self.origin.y + self.height() as isize)
    }

    pub fn width(&self) -> usize {
        self.size.width
    }

    pub fn height(&self) -> usize {
        self.size.height
    }

    pub fn size(&self) -> Size {
        self.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_from_origin_and_size_exposes_ranges_and_dimensions() {
        let rect = Rect::from_origin_and_size(
            Point { x: 2, y: -3 },
            Size {
                width: 4,
                height: 5,
            },
        );

        assert_eq!(rect.origin(), Point { x: 2, y: -3 });
        assert_eq!(rect.x_range(), 2..6);
        assert_eq!(rect.y_range(), -3..2);
        assert_eq!(rect.width(), 4);
        assert_eq!(rect.height(), 5);
        assert_eq!(
            rect.size(),
            Size {
                width: 4,
                height: 5,
            }
        );
    }

    #[test]
    fn rect_from_ranges_exposes_ranges_and_dimensions() {
        let rect = Rect::from_ranges(1..5, -2..3);

        assert_eq!(rect.origin(), Point { x: 1, y: -2 });
        assert_eq!(rect.x_range(), 1..5);
        assert_eq!(rect.y_range(), -2..3);
        assert_eq!(rect.width(), 4);
        assert_eq!(rect.height(), 5);
        assert_eq!(
            rect.size(),
            Size {
                width: 4,
                height: 5,
            }
        );
    }

    #[test]
    fn rect_from_empty_ranges_has_zero_size() {
        let rect = Rect::from_ranges(3..3, 4..4);

        assert_eq!(rect.origin(), Point { x: 3, y: 4 });
        assert_eq!(rect.x_range(), 3..3);
        assert_eq!(rect.y_range(), 4..4);
        assert_eq!(rect.width(), 0);
        assert_eq!(rect.height(), 0);
    }

    #[test]
    #[should_panic(expected = "reversed x range")]
    #[allow(clippy::reversed_empty_ranges)]
    fn rect_from_ranges_with_reversed_x_panics() {
        Rect::from_ranges(5..2, 0..3);
    }

    #[test]
    #[should_panic(expected = "reversed y range")]
    #[allow(clippy::reversed_empty_ranges)]
    fn rect_from_ranges_with_reversed_y_panics() {
        Rect::from_ranges(0..3, 4..1);
    }
}
