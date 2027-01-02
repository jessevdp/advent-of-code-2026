use std::num::TryFromIntError;

use crate::geometry::{Point, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CompactPoint {
    pub x: u8,
    pub y: u8,
}

impl CompactPoint {
    pub fn fits(size: Size) -> bool {
        size.width <= usize::from(u8::MAX) + 1 && size.height <= usize::from(u8::MAX) + 1
    }
}

impl From<CompactPoint> for Point {
    fn from(point: CompactPoint) -> Self {
        Self {
            x: isize::from(point.x),
            y: isize::from(point.y),
        }
    }
}

impl TryFrom<Point> for CompactPoint {
    type Error = TryFromIntError;

    fn try_from(point: Point) -> Result<Self, Self::Error> {
        Ok(Self {
            x: u8::try_from(point.x)?,
            y: u8::try_from(point.y)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_valid_point() {
        let point = Point { x: 42, y: 255 };
        let compact = CompactPoint::try_from(point).unwrap();

        assert_eq!(compact, CompactPoint { x: 42, y: 255 });
        assert_eq!(Point::from(compact), point);
    }

    #[test]
    fn rejects_negative_or_out_of_range_coordinates() {
        assert!(CompactPoint::try_from(Point { x: -1, y: 0 }).is_err());
        assert!(CompactPoint::try_from(Point { x: 256, y: 0 }).is_err());
        assert!(CompactPoint::try_from(Point { x: 0, y: 256 }).is_err());
    }

    #[test]
    fn fits_allows_up_to_256_per_axis() {
        assert!(CompactPoint::fits(Size {
            width: 256,
            height: 256,
        }));
        assert!(!CompactPoint::fits(Size {
            width: 257,
            height: 256,
        }));
        assert!(!CompactPoint::fits(Size {
            width: 256,
            height: 257,
        }));
    }
}
