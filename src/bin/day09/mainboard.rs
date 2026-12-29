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

#[derive(Default)]
struct UndoLog {
    recording: bool,
    tiles: Vec<(Point, Tile)>,
    paths: Vec<(Point, Option<Path>)>,
}

pub struct Mainboard {
    tiles: Grid<Tile>,
    paths: Grid<Option<Path>>,
    trace_capacity: usize,
    undo: UndoLog,
}

impl Mainboard {
    pub fn parse(input: &str) -> Self {
        let parsed = Grid::parse(input, Tile::parse);
        let trace_capacity = parsed
            .iter()
            .filter(|&(_, &tile)| tile != Tile::Obstruction)
            .count();

        let mut board = Self {
            tiles: Grid::filled(parsed.size(), Tile::Damaged),
            paths: Grid::filled(parsed.size(), None),
            trace_capacity,
            undo: UndoLog::default(),
        };

        for (point, &tile) in parsed.iter() {
            if tile == Tile::Obstruction {
                board.tiles.set(point, tile);
            } else if tile.is_trace() {
                board.place(point, tile);
            }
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

                let mut winner = None;
                for tile in [a, b] {
                    if self.is_valid_guess(point, tile) {
                        if winner.is_some() {
                            winner = None;
                            break;
                        }
                        winner = Some(tile);
                    }
                }

                if let Some(tile) = winner {
                    self.place_and_deduce(point, tile);
                    changed = true;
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

    fn is_valid_guess(&mut self, point: Point, tile: Tile) -> bool {
        self.start_recording();
        let valid = self.try_guess(point, tile);
        self.rollback();
        valid
    }

    fn try_guess(&mut self, point: Point, tile: Tile) -> bool {
        let Some(changed) = self.place_and_deduce(point, tile) else {
            // ran into a contradiction -> this future is impossible
            return false;
        };

        for p in once(point).chain(changed) {
            if let Some(path) = self.path_at(p)
                && path.is_loop()
                && path.len() < self.trace_capacity
            {
                // a change closed a loop that's too short -> this future is impossible
                return false;
            }
        }

        true
    }

    fn place_and_deduce(&mut self, point: Point, tile: Tile) -> Option<Vec<Point>> {
        self.place(point, tile);
        let neighbors: Vec<Point> = self.damaged_neighbors(point).collect();
        self.deduce_from(neighbors)
    }

    fn start_recording(&mut self) {
        self.undo.tiles.clear();
        self.undo.paths.clear();
        self.undo.recording = true;
    }

    fn rollback(&mut self) {
        self.undo.recording = false;
        while let Some((point, tile)) = self.undo.tiles.pop() {
            self.tiles.set(point, tile);
        }
        while let Some((point, path)) = self.undo.paths.pop() {
            self.paths.set(point, path);
        }
    }

    fn set_tile(&mut self, point: Point, tile: Tile) {
        if self.undo.recording {
            self.undo.tiles.push((point, self.tiles[point]));
        }
        self.tiles.set(point, tile);
    }

    fn set_path(&mut self, point: Point, path: Option<Path>) {
        if self.undo.recording {
            self.undo.paths.push((point, self.paths[point]));
        }
        self.paths.set(point, path);
    }

    fn record_path(&mut self, path: Path) {
        self.set_path(path.start(), Some(path));
        if path.end() != path.start() {
            self.set_path(path.end(), Some(path.reversed()));
        }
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
        self.set_tile(point, tile);
        self.connect(point, tile)
    }

    pub(crate) fn path_at(&self, point: Point) -> Option<Path> {
        self.paths[point]
    }

    fn connect(&mut self, point: Point, tile: Tile) -> Path {
        let [s1, s2] = tile.sides().expect("cannot connect non-trace tile");

        let path = match (
            self.connected_path(point, s1),
            self.connected_path(point, s2),
        ) {
            (None, None) => Path::single(point),
            (Some(p), None) | (None, Some(p)) => p.extend(point),
            (Some(p1), Some(p2)) => p1.merge(p2, point),
        };

        self.record_path(path);
        path
    }

    fn connected_path(&self, point: Point, side: Side) -> Option<Path> {
        let neighbor = point + side.vector();
        let &neighbor_tile = self.tiles.get(neighbor)?;
        if neighbor_tile.edge(side.opposite()) != Edge::Required {
            return None;
        }
        self.paths[neighbor]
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
