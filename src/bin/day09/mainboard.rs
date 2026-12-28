mod edge;
mod path;
mod side;
mod tile;

use std::fmt;
use std::iter::once;

use aoc::geometry::{Point, Vector};
use aoc::grid::{Grid, GridView};
use edge::{Edge, Edges};
use path::Path;
use side::Side;
use tile::Tile;

#[derive(Clone)]
pub struct Mainboard {
    tiles: Grid<Tile>,
    trace_capacity: usize,
}

impl Mainboard {
    pub fn parse(input: &str) -> Self {
        let tiles = Grid::parse(input, Tile::parse);
        let trace_capacity = tiles
            .iter()
            .filter(|&(_, &tile)| tile != Tile::Obstruction)
            .count();
        Self {
            tiles,
            trace_capacity,
        }
    }

    pub fn print_time(&self) -> usize {
        let mut total = 0;
        for (point, tile) in self.tiles.iter() {
            let x = point.x as usize;
            let y = point.y as usize;
            let factor = 1 + y + (x * 1000);
            total += tile.print_time() * factor;
        }
        total
    }

    pub fn repair_deducible(&mut self) {
        self.deduce_from(self.damaged_points());
    }

    pub fn repair_full(&mut self) {
        self.repair_deducible();

        loop {
            let mut changed = false;

            for point in self.damaged_points() {
                if self.tiles[point] != Tile::Damaged {
                    continue;
                }

                let mut possible = Tile::possible(self.edges(point));
                let (Some(a), Some(b), None) = (possible.next(), possible.next(), possible.next())
                else {
                    continue;
                };

                let mut possible_futures: Vec<_> = [a, b]
                    .into_iter()
                    .filter_map(|tile| self.try_repair_full_with_guess(point, tile))
                    .collect();

                if possible_futures.len() == 1 {
                    *self = possible_futures.pop().unwrap();
                    changed = true
                }
            }

            if !changed {
                break;
            }
        }

        if !self.damaged_points().is_empty() {
            panic!("could not fully repair mainboard")
        }
    }

    fn try_repair_full_with_guess(&self, point: Point, tile: Tile) -> Option<Self> {
        let mut clone = self.clone();
        clone.tiles.set(point, tile);

        let Some(changed) = clone.deduce_from(self.damaged_neighbors(point)) else {
            // ran into a contradiction -> this future is impossible
            return None;
        };

        for p in once(point).chain(changed) {
            let path = Path::walk(&clone, p);
            if path.is_loop() && path.len() < self.trace_capacity {
                // a change closed a loop that's too short -> this future is impossible
                return None;
            }
        }

        Some(clone)
    }

    fn deduce_from(&mut self, points: impl IntoIterator<Item = Point>) -> Option<Vec<Point>> {
        let mut queue: Vec<Point> = points.into_iter().collect();
        let mut changed = Vec::new();

        while let Some(point) = queue.pop() {
            if self.tiles[point] != Tile::Damaged {
                continue;
            }

            let mut possible = Tile::possible(self.edges(point));
            match (possible.next(), possible.next()) {
                (None, _) => return None,
                (Some(tile), None) => {
                    self.tiles.set(point, tile);
                    changed.push(point);
                    queue.extend(self.damaged_neighbors(point));
                }
                (Some(_), Some(_)) => continue,
            }
        }

        Some(changed)
    }

    fn damaged_points(&self) -> Vec<Point> {
        self.tiles
            .iter()
            .filter_map(|(point, &tile)| (tile == Tile::Damaged).then_some(point))
            .collect()
    }

    fn damaged_neighbors(&self, point: Point) -> impl Iterator<Item = Point> {
        self.neighbors(point)
            .filter_map(|(point, tile)| (tile == Tile::Damaged).then_some(point))
    }

    fn edges(&self, point: Point) -> Edges {
        Edges {
            top: self
                .tiles
                .get(point + Vector::UP)
                .map_or(Edge::Blocked, |tile| tile.edge(Side::Bottom)),
            bottom: self
                .tiles
                .get(point + Vector::DOWN)
                .map_or(Edge::Blocked, |tile| tile.edge(Side::Top)),
            left: self
                .tiles
                .get(point + Vector::LEFT)
                .map_or(Edge::Blocked, |tile| tile.edge(Side::Right)),
            right: self
                .tiles
                .get(point + Vector::RIGHT)
                .map_or(Edge::Blocked, |tile| tile.edge(Side::Left)),
        }
    }

    fn neighbors(&self, point: Point) -> impl Iterator<Item = (Point, Tile)> {
        [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
            .into_iter()
            .filter_map(move |dir| {
                let neighbor = point + dir;
                self.tiles.get(neighbor).map(|&tile| (neighbor, tile))
            })
    }
}

impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tiles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc::geometry::Point;

    #[test]
    fn parse_builds_grid_of_tiles() {
        let board = Mainboard::parse("F-7\n|#|\nL-J");

        assert_eq!(board.tiles.width(), 3);
        assert_eq!(board.tiles.height(), 3);
        assert_eq!(board.tiles[Point { x: 0, y: 0 }], Tile::BottomRight);
        assert_eq!(board.tiles[Point { x: 1, y: 1 }], Tile::Obstruction);
        assert_eq!(board.tiles[Point { x: 2, y: 2 }], Tile::TopLeft);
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

        for (point, &tile) in expected.tiles.iter() {
            assert_eq!(board.tiles[point], tile, "mismatch at {:?}", point);
        }
    }
}
