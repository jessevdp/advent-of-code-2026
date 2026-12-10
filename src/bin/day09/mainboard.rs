mod edge;
mod side;
mod tile;

use aoc::geometry::{Point, Vector};
use aoc::grid::{Cell, Grid};
use edge::{Edge, Edges};
use side::Side;
use tile::Tile;

pub struct Mainboard {
    grid: Grid<Tile>,
}

impl Mainboard {
    pub fn parse(input: &str) -> Self {
        let grid = Grid::parse(input, Tile::parse);
        Self { grid }
    }

    pub fn repair_deducible(&mut self) {
        let mut queue: Vec<_> = self
            .grid
            .iter()
            .filter(|c| c.value == Tile::Damaged)
            .map(|c| c.point)
            .collect();

        while let Some(point) = queue.pop() {
            if self.grid[point].value != Tile::Damaged {
                continue;
            }

            if self.deduce_point(point) {
                for neighbor in self.neighbors(point) {
                    if neighbor.value == Tile::Damaged {
                        queue.push(neighbor.point);
                    }
                }
            }
        }
    }

    fn deduce_point(&mut self, point: Point) -> bool {
        if let Some(cell) = self.grid.get(point) {
            let tile = cell.value;
            let edges = self.edges(point);
            if let Some(newtile) = Tile::from_edges(edges)
                && newtile != tile
            {
                self.grid.set(point, newtile);
                return true;
            }
        }

        false
    }

    fn edges(&self, point: Point) -> Edges {
        Edges {
            top: self
                .grid
                .get(point + Vector::UP)
                .map_or(Edge::Blocked, |c| c.value.edge(Side::Bottom)),
            bottom: self
                .grid
                .get(point + Vector::DOWN)
                .map_or(Edge::Blocked, |c| c.value.edge(Side::Top)),
            left: self
                .grid
                .get(point + Vector::LEFT)
                .map_or(Edge::Blocked, |c| c.value.edge(Side::Right)),
            right: self
                .grid
                .get(point + Vector::RIGHT)
                .map_or(Edge::Blocked, |c| c.value.edge(Side::Left)),
        }
    }

    fn neighbors(&self, point: Point) -> Vec<Cell<Tile>> {
        [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
            .into_iter()
            .filter_map(|dir| self.grid.get(point + dir).copied())
            .collect()
    }

    pub fn print_time(&self) -> usize {
        let mut total = 0;
        for cell in self.grid.iter() {
            let x = cell.point.x as usize;
            let y = cell.point.y as usize;
            let factor = 1 + y + (x * 1000);
            total += cell.value.print_time() * factor;
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc::geometry::Point;

    #[test]
    fn parse_builds_grid_of_tiles() {
        let board = Mainboard::parse("F-7\n|#|\nL-J");

        assert_eq!(board.grid.width(), 3);
        assert_eq!(board.grid.height(), 3);
        assert_eq!(board.grid[Point { x: 0, y: 0 }].value, Tile::BottomRight);
        assert_eq!(board.grid[Point { x: 1, y: 1 }].value, Tile::Obstruction);
        assert_eq!(board.grid[Point { x: 2, y: 2 }].value, Tile::TopLeft);
    }

    #[test]
    fn print_time_tiny_example() {
        let board = Mainboard::parse("F-7\n|#|\nL-J");
        assert_eq!(board.print_time(), 50104);
    }

    #[test]
    fn repair_deducible_matches_example() {
        let mut board = Mainboard::parse(
            "\
...#..
......
F...F.
L..7..
......
...#..",
        );
        let expected = Mainboard::parse(
            "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        );

        board.repair_deducible();

        for cell in expected.grid.iter() {
            assert_eq!(
                board.grid[cell.point].value, cell.value,
                "mismatch at {:?}",
                cell.point
            );
        }
    }
}
