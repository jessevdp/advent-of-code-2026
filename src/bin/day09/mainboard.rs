mod edge;
mod path;
mod side;
mod tile;

use aoc::geometry::{Point, Vector};
use aoc::grid::{Cell, Grid};
use edge::{Edge, Edges};
use side::Side;
use tile::Tile;

#[derive(Clone)]
pub struct Mainboard {
    grid: Grid<Tile>,
    trace_capacity: usize,
}

impl Mainboard {
    pub fn parse(input: &str) -> Self {
        let grid = Grid::parse(input, Tile::parse);
        let trace_capacity = grid
            .iter()
            .filter(|cell| cell.value != Tile::Obstruction)
            .count();
        Self {
            grid,
            trace_capacity,
        }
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

    pub fn repair_deducible(&mut self) {
        self.deduce_from(self.damaged_points());
    }

    fn deduce_from(&mut self, mut queue: Vec<Point>) -> Option<Vec<Point>> {
        let mut changed = Vec::new();

        while let Some(point) = queue.pop() {
            if self.grid[point].value != Tile::Damaged {
                continue;
            }

            match Tile::possible(self.edges(point)).as_slice() {
                [] => return None,
                &[tile] => {
                    self.grid.set(point, tile);
                    changed.push(point);
                    queue.extend(self.damaged_neighbors(point));
                }
                _ => continue,
            }
        }

        Some(changed)
    }

    fn damaged_points(&self) -> Vec<Point> {
        self.grid
            .iter()
            .filter(|c| c.value == Tile::Damaged)
            .map(|c| c.point)
            .collect()
    }

    fn damaged_neighbors(&self, point: Point) -> Vec<Point> {
        self.neighbors(point)
            .into_iter()
            .filter(|c| c.value == Tile::Damaged)
            .map(|c| c.point)
            .collect()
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
