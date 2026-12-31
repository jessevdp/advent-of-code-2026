use crate::geometry::Point;

#[derive(Debug, Clone, Copy, Eq)]
pub struct Path {
    start: Point,
    end: Point,
    len: usize,
}

impl Path {
    pub fn single(point: Point) -> Self {
        Self {
            start: point,
            end: point,
            len: 1,
        }
    }

    pub fn extend(self, point: Point) -> Self {
        Self {
            start: point,
            end: self.end,
            len: self.len + 1,
        }
    }

    pub fn merge(self, other: Self, point: Point) -> Self {
        if self == other {
            Self {
                start: point,
                end: point,
                len: self.len + 1,
            }
        } else {
            Self {
                start: self.end,
                end: other.end,
                len: self.len + other.len + 1,
            }
        }
    }

    pub fn reversed(self) -> Self {
        Self {
            start: self.end,
            end: self.start,
            len: self.len,
        }
    }

    pub fn start(&self) -> Point {
        self.start
    }

    pub fn end(&self) -> Point {
        self.end
    }

    pub fn is_loop(&self) -> bool {
        self.len > 1 && self.start == self.end
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len
            && ((self.start, self.end) == (other.start, other.end)
                || (self.start, self.end) == (other.end, other.start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solutions::day09::mainboard::Mainboard;
    use crate::solutions::day09::mainboard::tile::Tile;

    #[test]
    fn complete_loop() {
        let board = Mainboard::parse("F-7\n|#|\nL-J");
        let path = board.path_at(Point { x: 2, y: 2 }).unwrap();

        assert!(path.is_loop());
        assert_eq!(path.len(), 8);
    }

    #[test]
    fn early_loop() {
        let mut board = Mainboard::parse("F7..\nL...");
        let path = board.place(Point { x: 1, y: 1 }, Tile::TopLeft);

        assert!(path.is_loop());
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn open_path_stops_at_damaged() {
        let board = Mainboard::parse("F-7\nL..");
        let path = board.path_at(Point { x: 2, y: 0 }).unwrap();

        assert!(!path.is_loop());
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn damaged_or_obstruction_has_no_path() {
        let board = Mainboard::parse("F.#\n...");

        assert!(board.path_at(Point { x: 1, y: 0 }).is_none());
        assert!(board.path_at(Point { x: 2, y: 0 }).is_none());
    }
}
