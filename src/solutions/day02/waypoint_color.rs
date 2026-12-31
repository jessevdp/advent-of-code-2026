#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaypointColor {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl WaypointColor {
    pub fn distance_to(self, other: Self) -> u64 {
        if self == other {
            6
        } else {
            (other.index() + 6 - self.index()) % 6
        }
    }

    pub fn index(self) -> u64 {
        match self {
            WaypointColor::R => 6,
            WaypointColor::O => 1,
            WaypointColor::Y => 2,
            WaypointColor::G => 3,
            WaypointColor::B => 4,
            WaypointColor::V => 5,
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(WaypointColor::R),
            'o' => Some(WaypointColor::O),
            'y' => Some(WaypointColor::Y),
            'g' => Some(WaypointColor::G),
            'b' => Some(WaypointColor::B),
            'v' => Some(WaypointColor::V),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_char_works() {
        assert_eq!(WaypointColor::from_char('r').unwrap(), WaypointColor::R);
        assert_eq!(WaypointColor::from_char('o').unwrap(), WaypointColor::O);
        assert_eq!(WaypointColor::from_char('y').unwrap(), WaypointColor::Y);
        assert_eq!(WaypointColor::from_char('g').unwrap(), WaypointColor::G);
        assert_eq!(WaypointColor::from_char('b').unwrap(), WaypointColor::B);
        assert_eq!(WaypointColor::from_char('v').unwrap(), WaypointColor::V);
    }

    #[test]
    fn distance_to_works() {
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::O), 1);
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::Y), 2);
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::G), 3);
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::B), 4);
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::V), 5);
        assert_eq!(WaypointColor::R.distance_to(WaypointColor::R), 6);

        assert_eq!(WaypointColor::O.distance_to(WaypointColor::Y), 1);
        assert_eq!(WaypointColor::O.distance_to(WaypointColor::G), 2);
        assert_eq!(WaypointColor::O.distance_to(WaypointColor::B), 3);
        assert_eq!(WaypointColor::O.distance_to(WaypointColor::V), 4);
        assert_eq!(WaypointColor::O.distance_to(WaypointColor::R), 5);
        assert_eq!(WaypointColor::O.distance_to(WaypointColor::O), 6);

        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::G), 1);
        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::B), 2);
        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::V), 3);
        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::R), 4);
        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::O), 5);
        assert_eq!(WaypointColor::Y.distance_to(WaypointColor::Y), 6);

        assert_eq!(WaypointColor::G.distance_to(WaypointColor::B), 1);
        assert_eq!(WaypointColor::G.distance_to(WaypointColor::V), 2);
        assert_eq!(WaypointColor::G.distance_to(WaypointColor::R), 3);
        assert_eq!(WaypointColor::G.distance_to(WaypointColor::O), 4);
        assert_eq!(WaypointColor::G.distance_to(WaypointColor::Y), 5);
        assert_eq!(WaypointColor::G.distance_to(WaypointColor::G), 6);

        assert_eq!(WaypointColor::B.distance_to(WaypointColor::V), 1);
        assert_eq!(WaypointColor::B.distance_to(WaypointColor::R), 2);
        assert_eq!(WaypointColor::B.distance_to(WaypointColor::O), 3);
        assert_eq!(WaypointColor::B.distance_to(WaypointColor::Y), 4);
        assert_eq!(WaypointColor::B.distance_to(WaypointColor::G), 5);
        assert_eq!(WaypointColor::B.distance_to(WaypointColor::B), 6);

        assert_eq!(WaypointColor::V.distance_to(WaypointColor::R), 1);
        assert_eq!(WaypointColor::V.distance_to(WaypointColor::O), 2);
        assert_eq!(WaypointColor::V.distance_to(WaypointColor::Y), 3);
        assert_eq!(WaypointColor::V.distance_to(WaypointColor::G), 4);
        assert_eq!(WaypointColor::V.distance_to(WaypointColor::B), 5);
        assert_eq!(WaypointColor::V.distance_to(WaypointColor::V), 6);
    }
}
