use aoc::geometry::Point;
use aoc::grid::GridView;

use super::Mainboard;
use super::edge::Edge;
use super::tile::Tile;

pub struct Path {
    points: Vec<Point>,
}

impl Path {
    pub fn walk(mainboard: &Mainboard, start: Point) -> Self {
        let mut path = Self {
            points: vec![start],
        };
        let mut current_point = start;
        let Some(mut current_exit_side) = mainboard.grid[start].sides().map(|sides| sides[0])
        else {
            return path;
        };

        while !path.is_loop() {
            let next = current_point + current_exit_side.vector();

            let Some(&tile) = mainboard.grid.get(next) else {
                break;
            };

            let entry_side = current_exit_side.opposite();

            if tile == Tile::Damaged || tile.edge(entry_side) == Edge::Blocked {
                break;
            }

            path.points.push(next);
            current_point = next;
            current_exit_side = tile.exit_side(entry_side).unwrap();
        }

        path
    }

    pub fn is_loop(&self) -> bool {
        self.points.len() > 1 && self.start() == self.current()
    }

    pub fn len(&self) -> usize {
        if self.is_loop() {
            self.points.len() - 1
        } else {
            self.points.len()
        }
    }

    fn start(&self) -> Point {
        self.points[0]
    }

    fn current(&self) -> Point {
        self.points[self.points.len() - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_complete_loop() {
        let board = Mainboard::parse("F-7\n|#|\nL-J");
        let path = Path::walk(&board, Point { x: 0, y: 0 });

        assert!(path.is_loop());
        assert_eq!(path.len(), 8);
    }

    #[test]
    fn walk_early_loop() {
        let board = Mainboard::parse("F7..\nLJ..");
        let path = Path::walk(&board, Point { x: 0, y: 0 });

        assert!(path.is_loop());
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn walk_stops_at_damaged() {
        let board = Mainboard::parse("F-7\nL..");
        let path = Path::walk(&board, Point { x: 0, y: 0 });

        assert!(!path.is_loop());
    }

    #[test]
    fn walk_on_damaged_or_obstruction() {
        let board = Mainboard::parse("F.#\n...");

        let damaged = Path::walk(&board, Point { x: 1, y: 0 });
        assert!(!damaged.is_loop());
        assert_eq!(damaged.len(), 1);

        let obstruction = Path::walk(&board, Point { x: 2, y: 0 });
        assert!(!obstruction.is_loop());
        assert_eq!(obstruction.len(), 1);
    }
}
