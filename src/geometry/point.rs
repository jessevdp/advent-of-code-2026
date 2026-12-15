use std::ops::{Add, Sub};

use super::Vector;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub fn manhattan_distance_to(&self, other: Point) -> usize {
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);
        dx + dy
    }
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

    #[test]
    fn manhattan_distance_to_same_point_is_zero() {
        let point = Point { x: 3, y: -4 };

        assert_eq!(point.manhattan_distance_to(point), 0);
    }

    #[test]
    fn manhattan_distance_to_returns_sum_of_axis_differences() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: 4, y: 6 };
        assert_eq!(a.manhattan_distance_to(b), 7);
        assert_eq!(b.manhattan_distance_to(a), 7);

        let c = Point { x: -2, y: 5 };
        let d = Point { x: 3, y: -1 };
        assert_eq!(c.manhattan_distance_to(d), 11);
        assert_eq!(d.manhattan_distance_to(c), 11);
    }
}
