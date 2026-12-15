use std::ops::{Add, Sub};

use super::Vector;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Add<Vector> for Point {
    type Output = Self;

    fn add(self, rhs: Vector) -> Self::Output {
        Point {
            x: self.x + rhs.dx,
            y: self.y + rhs.dy,
        }
    }
}

impl Sub<Vector> for Point {
    type Output = Self;

    fn sub(self, rhs: Vector) -> Self::Output {
        Point {
            x: self.x - rhs.dx,
            y: self.y - rhs.dy,
        }
    }
}

impl Sub<Point> for Point {
    type Output = Vector;

    fn sub(self, rhs: Point) -> Self::Output {
        Vector {
            dx: self.x - rhs.x,
            dy: self.y - rhs.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_plus_vector_translates_point() {
        let point = Point { x: 2, y: 3 };
        let vector = Vector { dx: 1, dy: -2 };

        assert_eq!(point + vector, Point { x: 3, y: 1 });
    }

    #[test]
    fn point_minus_vector_translates_point() {
        let point = Point { x: 3, y: 1 };
        let vector = Vector { dx: 1, dy: -2 };

        assert_eq!(point - vector, Point { x: 2, y: 3 });
    }

    #[test]
    fn point_minus_point_returns_vector() {
        let a = Point { x: 5, y: 2 };
        let b = Point { x: 2, y: 6 };

        assert_eq!(a - b, Vector { dx: 3, dy: -4 });
    }
}
