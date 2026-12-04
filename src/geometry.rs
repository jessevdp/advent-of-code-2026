use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vector {
    pub dx: isize,
    pub dy: isize,
}

impl Vector {
    pub const UP: Self = Self { dx: 0, dy: -1 };
    pub const DOWN: Self = Self { dx: 0, dy: 1 };
    pub const LEFT: Self = Self { dx: -1, dy: 0 };
    pub const RIGHT: Self = Self { dx: 1, dy: 0 };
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

impl Add<Vector> for Vector {
    type Output = Self;

    fn add(self, rhs: Vector) -> Self::Output {
        Vector {
            dx: self.dx + rhs.dx,
            dy: self.dy + rhs.dy,
        }
    }
}

impl Mul<isize> for Vector {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Vector {
            dx: self.dx * rhs,
            dy: self.dy * rhs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_constants_match_screen_coordinates() {
        assert_eq!(Vector::UP, Vector { dx: 0, dy: -1 });
        assert_eq!(Vector::DOWN, Vector { dx: 0, dy: 1 });
        assert_eq!(Vector::LEFT, Vector { dx: -1, dy: 0 });
        assert_eq!(Vector::RIGHT, Vector { dx: 1, dy: 0 });
    }

    #[test]
    fn point_plus_vector_translates_point() {
        let point = Point { x: 2, y: 3 };
        let vector = Vector { dx: 1, dy: -2 };

        assert_eq!(point + vector, Point { x: 3, y: 1 });
    }

    #[test]
    fn vector_plus_vector_adds_components() {
        assert_eq!(Vector { dx: 1, dy: 2 } + Vector { dx: 3, dy: 4 }, Vector { dx: 4, dy: 6 });
    }

    #[test]
    fn vector_multiplied_by_scalar_scales_components() {
        let vector = Vector { dx: 1, dy: -2 };

        assert_eq!(vector * 3, Vector { dx: 3, dy: -6 });
    }
}
