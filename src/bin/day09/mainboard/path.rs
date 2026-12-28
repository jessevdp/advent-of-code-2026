use std::num::NonZeroU16;

use aoc::geometry::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Endpoint {
    other: u16,
    len: NonZeroU16,
}

impl Endpoint {
    pub fn new(other: u16, len: u16) -> Self {
        Self {
            other,
            len: NonZeroU16::new(len).expect("path length must be non-zero"),
        }
    }

    pub fn other(self) -> u16 {
        self.other
    }

    pub fn len(self) -> u16 {
        self.len.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Path {
    start: Point,
    end: Point,
    len: usize,
}

impl Path {
    pub fn new(start: Point, end: Point, len: usize) -> Self {
        Self { start, end, len }
    }

    pub fn is_loop(&self) -> bool {
        self.len > 1 && self.start == self.end
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mainboard::Mainboard;
    use crate::mainboard::tile::Tile;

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
