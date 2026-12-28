use aoc::geometry::Point;
use aoc::grid::GridView;

use super::Mainboard;
use super::edge::Edge;
use super::tile::Tile;

pub struct Path {
    start: Point,
    end: Point,
    steps: usize,
}

impl Path {
    pub fn walk(mainboard: &Mainboard, start: Point) -> Self {
        let mut path = Self {
            start,
            end: start,
            steps: 0,
        };
        let Some(mut current_exit_side) = mainboard.tiles[start].sides().map(|sides| sides[0])
        else {
            return path;
        };

        while !path.is_loop() {
            let next = path.end + current_exit_side.vector();

            let Some(&tile) = mainboard.tiles.get(next) else {
                break;
            };

            let entry_side = current_exit_side.opposite();

            if tile == Tile::Damaged || tile.edge(entry_side) == Edge::Blocked {
                break;
            }

            path.end = next;
            path.steps += 1;
            current_exit_side = tile.exit_side(entry_side).unwrap();
        }

        path
    }

    pub fn is_loop(&self) -> bool {
        self.steps > 0 && self.start == self.end
    }

    pub fn len(&self) -> usize {
        if self.is_loop() {
            self.steps
        } else {
            self.steps + 1
        }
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
