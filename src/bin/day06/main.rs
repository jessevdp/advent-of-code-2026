use std::collections::HashMap;

use aoc::geometry::{Point, Vector};
use aoc::grid::{Grid, Size};

use aoc::runner;

fn main() {
    runner::run(6, part1, part2);
}

fn part1(input: &str) -> u64 {
    let wiring = Wiring::parse(input);
    let grid = wiring.build_grid();

    assert_ne!(
        grid.width() % 2,
        0,
        "grid with width: {} does not have a clear center",
        grid.width()
    );

    assert_ne!(
        grid.height() % 2,
        0,
        "grid with height: {} does not have a clear center",
        grid.height()
    );

    let center = Point {
        x: ((grid.width() - 1) / 2) as isize,
        y: ((grid.height() - 1) / 2) as isize,
    };

    grid[center].value
}

fn part2(input: &str) -> String {
    let anchors = [
        (1, Point { x: 47, y: 30 }),
        (2, Point { x: 29, y: 59 }),
        (3, Point { x: 56, y: 35 }),
    ];
    solve_part2(input, &anchors, 2026)
}

fn solve_part2(input: &str, anchors: &[(Id, Point)], target: Id) -> String {
    let wiring = Wiring::parse(input);
    let grid = wiring.build_grid();

    let orientations = [
        grid.rotate_90_cw(),
        grid.rotate_90_cw().rotate_90_cw(),
        grid.rotate_90_cw().rotate_90_cw().rotate_90_cw(),
        grid.flip_horizontal(),
        grid.flip_horizontal().rotate_90_cw(),
        grid.flip_horizontal().rotate_90_cw().rotate_90_cw(),
        grid.flip_horizontal()
            .rotate_90_cw()
            .rotate_90_cw()
            .rotate_90_cw(),
        grid,
    ];

    let &[(anchor_id, anchor_world_pos), ref other_anchors @ ..] = anchors else {
        panic!("need at least one anchor");
    };

    let others_relative_to_anchor: Vec<_> = other_anchors
        .iter()
        .map(|(id, world_pos)| (*id, *world_pos - anchor_world_pos))
        .collect();

    let point_of = |grid: &Grid<Id>, id: Id| {
        grid.iter()
            .find(|cell| cell.value == id)
            .unwrap()
            .point
    };

    for grid in orientations {
        let anchor_grid_pos = point_of(&grid, anchor_id);

        let grid_to_world = anchor_world_pos - anchor_grid_pos;

        let anchor_matches = |&(id, vector_from_anchor)| {
            let Some(cell) = grid.get(anchor_grid_pos + vector_from_anchor) else {
                return false;
            };
            cell.value == id
        };

        if others_relative_to_anchor.iter().all(anchor_matches) {
            let target_grid_pos = point_of(&grid, target);
            let target_world_pos = target_grid_pos + grid_to_world;
            return format!("{},{}", target_world_pos.x, target_world_pos.y);
        }
    }

    panic!("not solveable")
}

type Id = u64;

#[derive(Debug, PartialEq, Eq)]
enum TileKind {
    Corner,
    Edge,
    Interior,
}

struct Wiring {
    neighbors_by_id: HashMap<Id, Vec<Id>>,
}

impl Wiring {
    fn parse(input: &str) -> Self {
        let mut neighbors_by_id: HashMap<Id, Vec<Id>> = HashMap::new();

        for line in input.lines() {
            let mut ids = line.split(['-', ',']).map(|id| id.parse::<Id>().unwrap());
            let key = ids.next().unwrap();

            for neighbor in ids {
                neighbors_by_id.entry(key).or_default().push(neighbor);
                neighbors_by_id.entry(neighbor).or_default().push(key);
            }
        }

        Self { neighbors_by_id }
    }

    fn neighbors(&self, id: Id) -> &[Id] {
        &self.neighbors_by_id[&id]
    }

    fn kind(&self, id: Id) -> TileKind {
        match self.neighbors(id).len() {
            2 => TileKind::Corner,
            3 => TileKind::Edge,
            4 => TileKind::Interior,
            n => panic!("id {id} has unexpected neighbor count {n}"),
        }
    }

    fn corners(&self) -> Vec<Id> {
        self.neighbors_by_id
            .keys()
            .copied()
            .filter(|&id| self.kind(id) == TileKind::Corner)
            .collect()
    }

    fn edges_for(&self, corner_id: Id) -> (Vec<Id>, Vec<Id>) {
        let &[a, b] = self.neighbors(corner_id) else {
            panic!("id: {corner_id} is not a corner");
        };

        (
            self.expand_edge(corner_id, a),
            self.expand_edge(corner_id, b),
        )
    }

    fn expand_edge(&self, corner_id: Id, first_edge_id: Id) -> Vec<Id> {
        assert_eq!(
            self.kind(corner_id),
            TileKind::Corner,
            "id: {corner_id} is not a corner"
        );
        assert_eq!(
            self.kind(first_edge_id),
            TileKind::Edge,
            "id: {first_edge_id} is not an edge"
        );
        assert!(
            self.neighbors(corner_id).contains(&first_edge_id),
            "{first_edge_id} is not a neighbor of {corner_id}"
        );

        let mut edge = vec![corner_id, first_edge_id];
        let mut previous = corner_id;
        let mut current = first_edge_id;

        while self.kind(current) != TileKind::Corner {
            let next = *self
                .neighbors(current)
                .iter()
                .find(|&&id| id != previous && self.kind(id) != TileKind::Interior)
                .unwrap();
            edge.push(next);
            previous = current;
            current = next;
        }

        edge
    }

    fn build_grid(&self) -> Grid<Id> {
        let corner = self.corners()[0];
        let (top_edge, left_edge) = self.edges_for(corner);

        let height = left_edge.len();
        let width = top_edge.len();

        let mut grid = Grid::filled(Size { height, width }, None);

        for (x, id) in top_edge.iter().enumerate() {
            grid.set(
                Point {
                    x: x as isize,
                    y: 0,
                },
                Some(*id),
            );
        }

        for (y, id) in left_edge.iter().enumerate() {
            grid.set(
                Point {
                    y: y as isize,
                    x: 0,
                },
                Some(*id),
            );
        }

        for y in 1..height {
            for x in 1..width {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                let top = grid[point + Vector::UP].value.unwrap();
                let left = grid[point + Vector::LEFT].value.unwrap();
                let top_left = grid[point + Vector::UP + Vector::LEFT].value.unwrap();

                let value = self
                    .neighbors(top)
                    .iter()
                    .copied()
                    .find(|id| self.neighbors(left).contains(id) && *id != top_left)
                    .unwrap();

                grid.set(point, Some(value));
            }
        }

        grid.map(|v| v.unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_matches_example() {
        let anchors = [
            (1, Point { x: 11, y: 20 }),
            (2, Point { x: 10, y: 22 }),
            (3, Point { x: 12, y: 20 }),
        ];
        assert_eq!(solve_part2(EXAMPLE, &anchors, 7), "12,22");
    }
}
