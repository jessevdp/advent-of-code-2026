use crate::geometry::Vector;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub fn vector(self) -> Vector {
        match self {
            Self::Top => Vector::UP,
            Self::Bottom => Vector::DOWN,
            Self::Left => Vector::LEFT,
            Self::Right => Vector::RIGHT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Side::*;

    #[test]
    fn opposite_flips_all_sides() {
        assert_eq!(Top.opposite(), Bottom);
        assert_eq!(Bottom.opposite(), Top);
        assert_eq!(Left.opposite(), Right);
        assert_eq!(Right.opposite(), Left);
    }

    #[test]
    fn vector_maps_all_sides() {
        assert_eq!(Top.vector(), Vector::UP);
        assert_eq!(Bottom.vector(), Vector::DOWN);
        assert_eq!(Left.vector(), Vector::LEFT);
        assert_eq!(Right.vector(), Vector::RIGHT);
    }
}
