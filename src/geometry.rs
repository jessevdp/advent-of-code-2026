use std::ops::{Add, Mul, Sub};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

impl Vector {
    pub const UP: Self = Self { dx: 0, dy: -1 };
    pub const DOWN: Self = Self { dx: 0, dy: 1 };
    pub const LEFT: Self = Self { dx: -1, dy: 0 };
    pub const RIGHT: Self = Self { dx: 1, dy: 0 };

    pub fn rotate_90_cw(self) -> Self {
        Self {
            dx: -self.dy,
            dy: self.dx,
        }
    }

    pub fn rotate_90_ccw(self) -> Self {
        Self {
            dx: self.dy,
            dy: -self.dx,
        }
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
    fn vector_plus_vector_adds_components() {
        assert_eq!(
            Vector { dx: 1, dy: 2 } + Vector { dx: 3, dy: 4 },
            Vector { dx: 4, dy: 6 }
        );
    }

    #[test]
    fn vector_multiplied_by_scalar_scales_components() {
        let vector = Vector { dx: 1, dy: -2 };

        assert_eq!(vector * 3, Vector { dx: 3, dy: -6 });
    }

    #[test]
    fn rotate_90_cw_turns_clockwise_in_screen_coordinates() {
        assert_eq!(Vector::UP.rotate_90_cw(), Vector::RIGHT);
        assert_eq!(Vector::RIGHT.rotate_90_cw(), Vector::DOWN);
        assert_eq!(Vector::DOWN.rotate_90_cw(), Vector::LEFT);
        assert_eq!(Vector::LEFT.rotate_90_cw(), Vector::UP);

        let v = Vector { dx: 3, dy: 1 };
        assert_eq!(v.rotate_90_cw(), Vector { dx: -1, dy: 3 });
        assert_eq!(v.rotate_90_cw().rotate_90_cw(), Vector { dx: -3, dy: -1 });
        assert_eq!(
            v.rotate_90_cw().rotate_90_cw().rotate_90_cw(),
            Vector { dx: 1, dy: -3 }
        );
        assert_eq!(
            v.rotate_90_cw()
                .rotate_90_cw()
                .rotate_90_cw()
                .rotate_90_cw(),
            v
        );
    }

    #[test]
    fn rotate_90_ccw_turns_counter_clockwise_in_screen_coordinates() {
        assert_eq!(Vector::UP.rotate_90_ccw(), Vector::LEFT);
        assert_eq!(Vector::LEFT.rotate_90_ccw(), Vector::DOWN);
        assert_eq!(Vector::DOWN.rotate_90_ccw(), Vector::RIGHT);
        assert_eq!(Vector::RIGHT.rotate_90_ccw(), Vector::UP);

        let v = Vector { dx: 3, dy: 1 };
        assert_eq!(v.rotate_90_ccw(), Vector { dx: 1, dy: -3 });
        assert_eq!(v.rotate_90_ccw().rotate_90_ccw(), Vector { dx: -3, dy: -1 });
        assert_eq!(
            v.rotate_90_ccw().rotate_90_ccw().rotate_90_ccw(),
            Vector { dx: -1, dy: 3 }
        );
        assert_eq!(
            v.rotate_90_ccw()
                .rotate_90_ccw()
                .rotate_90_ccw()
                .rotate_90_ccw(),
            v
        );
    }
}
