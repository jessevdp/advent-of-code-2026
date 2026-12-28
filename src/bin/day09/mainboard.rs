mod edge;
mod path;
mod side;
mod tile;

use std::fmt;
use std::iter::once;

use aoc::geometry::{Point, Vector};
use aoc::grid::{Grid, GridView};
use edge::{Edge, Edges};
use path::{Endpoint, Path};
use side::Side;
use tile::Tile;

#[derive(Clone)]
pub struct Mainboard {
    tiles: Grid<Tile>,
    endpoints: Grid<Option<Endpoint>>,
    trace_capacity: usize,
}

impl Mainboard {
    pub fn parse(input: &str) -> Self {
        let tiles = Grid::parse(input, Tile::parse);
        let cell_count = tiles.width() * tiles.height();
        assert!(cell_count <= u16::MAX as usize, "grid too large");

        let trace_capacity = tiles
            .iter()
            .filter(|&(_, &tile)| tile != Tile::Obstruction)
            .count();
        let endpoints = Grid::new(tiles.size(), vec![None; cell_count]);

        let mut board = Self {
            tiles,
            endpoints,
            trace_capacity,
        };

        let initial_traces: Vec<_> = board
            .tiles
            .iter()
            .filter_map(|(point, &tile)| tile.sides().map(|_| (point, tile)))
            .collect();
        for (point, tile) in initial_traces {
            board.connect(point, tile);
        }

        board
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
        clone.place(point, tile);

        let Some(changed) = clone.deduce_from(self.damaged_neighbors(point)) else {
            // ran into a contradiction -> this future is impossible
            return None;
        };

        for p in once(point).chain(changed) {
            if let Some(path) = clone.path_at(p)
                && path.is_loop()
                && path.len() < self.trace_capacity
            {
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
                    self.place(point, tile);
                    changed.push(point);
                    queue.extend(self.damaged_neighbors(point));
                }
                (Some(_), Some(_)) => continue,
            }
        }

        Some(changed)
    }

    pub(crate) fn place(&mut self, point: Point, tile: Tile) -> Path {
        self.tiles.set(point, tile);
        self.connect(point, tile)
    }

    pub(crate) fn path_at(&self, point: Point) -> Option<Path> {
        let ep = self.endpoints[point]?;
        Some(Path::new(
            point,
            self.index_point(ep.other()),
            ep.len() as usize,
        ))
    }

    fn connect(&mut self, point: Point, tile: Tile) -> Path {
        let idx = self.point_index(point);
        let Some([s1, s2]) = tile.sides() else {
            return Path::new(point, point, 1);
        };

        let c1 = self.connected_endpoint(point, s1);
        let c2 = self.connected_endpoint(point, s2);

        match (c1, c2) {
            (None, None) => {
                self.endpoints.set(point, Some(Endpoint::new(idx, 1)));
                Path::new(point, point, 1)
            }
            (Some((_, ep)), None) | (None, Some((_, ep))) => {
                let end = ep.other();
                let len = ep.len() + 1;
                self.endpoints.set(point, Some(Endpoint::new(end, len)));
                self.endpoints
                    .set(self.index_point(end), Some(Endpoint::new(idx, len)));
                Path::new(point, self.index_point(end), len as usize)
            }
            (Some((_, ep1)), Some((n2_idx, ep2))) => {
                if ep1.other() == n2_idx {
                    let len = ep1.len() + 1;
                    self.endpoints.set(point, Some(Endpoint::new(idx, len)));
                    Path::new(point, point, len as usize)
                } else {
                    let end1 = ep1.other();
                    let end2 = ep2.other();
                    let len = ep1.len() + ep2.len() + 1;
                    self.endpoints
                        .set(self.index_point(end1), Some(Endpoint::new(end2, len)));
                    self.endpoints
                        .set(self.index_point(end2), Some(Endpoint::new(end1, len)));
                    Path::new(self.index_point(end1), self.index_point(end2), len as usize)
                }
            }
        }
    }

    fn connected_endpoint(&self, point: Point, side: Side) -> Option<(u16, Endpoint)> {
        let neighbor = point + side.vector();
        let &neighbor_tile = self.tiles.get(neighbor)?;
        if neighbor_tile.edge(side.opposite()) != Edge::Required {
            return None;
        }
        let ep = self.endpoints[neighbor]?;
        Some((self.point_index(neighbor), ep))
    }

    fn point_index(&self, point: Point) -> u16 {
        (point.y as usize * self.tiles.width() + point.x as usize) as u16
    }

    fn index_point(&self, index: u16) -> Point {
        let width = self.tiles.width();
        let index = index as usize;
        Point {
            x: (index % width) as isize,
            y: (index / width) as isize,
        }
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
