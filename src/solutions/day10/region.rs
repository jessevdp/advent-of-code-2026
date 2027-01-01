use crate::geometry::{Point, Vector};
use crate::grid::{Grid, GridView};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DirectionCounts {
    pub up: usize,
    pub down: usize,
    pub left: usize,
    pub right: usize,
}

impl DirectionCounts {
    pub fn max(self, other: Self) -> Self {
        Self {
            up: self.up.max(other.up),
            down: self.down.max(other.down),
            left: self.left.max(other.left),
            right: self.right.max(other.right),
        }
    }

    pub fn total(self) -> usize {
        self.up + self.down + self.left + self.right
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Crystal,
    Path,
    Shelter,
}

#[derive(Debug)]
pub struct Region {
    grid: Grid<Tile>,
    robots: Vec<Point>,
}

impl Region {
    pub fn parse(input: &str) -> Self {
        let chargrid = Grid::parse(input, std::convert::identity);

        let robots = chargrid
            .iter()
            .filter_map(|(point, &char)| (char == '@').then_some(point))
            .collect();

        let grid = chargrid.map(|char| match char {
            '#' => Tile::Crystal,
            'S' => Tile::Shelter,
            '@' | '.' => Tile::Path,
            _ => panic!("unexpected char in region grid: {char:?}"),
        });

        Self { grid, robots }
    }

    pub fn parse_all(input: &str) -> Vec<Self> {
        input.trim().split("\n\n").map(Self::parse).collect()
    }

    pub fn robots(&self) -> &[Point] {
        &self.robots
    }

    pub fn shelters(&self) -> impl Iterator<Item = Point> {
        self.grid
            .iter()
            .filter_map(|(point, &tile)| (tile == Tile::Shelter).then_some(point))
    }

    pub fn neighbors(&self, point: Point) -> impl Iterator<Item = Point> {
        [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
            .into_iter()
            .filter_map(move |direction| {
                let neighbor = point + direction;
                self.is_walkable(neighbor).then_some(neighbor)
            })
    }

    pub fn step(&self, point: Point, direction: Vector) -> Point {
        let neighbor = point + direction;
        if self.is_walkable(neighbor) {
            neighbor
        } else {
            point
        }
    }

    fn is_walkable(&self, point: Point) -> bool {
        self.grid
            .get(point)
            .is_some_and(|&tile| tile != Tile::Crystal)
    }

    pub fn broadcast(&self, positions: &[Point], direction: Vector) -> Option<Vec<Point>> {
        let moved = positions
            .iter()
            .map(|&point| self.step(point, direction))
            .collect();

        if moved == positions {
            None
        } else {
            Some(moved)
        }
    }

    pub fn is_shelter(&self, point: Point) -> bool {
        self.grid.get(point) == Some(&Tile::Shelter)
    }

    pub fn all_in_shelters(&self, positions: &[Point]) -> bool {
        positions.iter().all(|&point| self.is_shelter(point))
    }

    pub fn min_direction_counts_to_shelters(&self) -> Grid<Option<DirectionCounts>> {
        let mut counts = Grid::filled(self.grid.size(), None::<DirectionCounts>);

        for shelter in self.shelters() {
            for target_dir in [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT] {
                let reached_nodes = crate::pathfinding::weighted(shelter, |&point| {
                    self.neighbors(point).map(move |neighbor| {
                        (neighbor, usize::from(point - neighbor == target_dir))
                    })
                })
                .reachable_costs();

                for reached in reached_nodes {
                    let point = reached.node;
                    let mut entry = counts[point].unwrap_or_default();
                    match target_dir {
                        Vector::UP => entry.up = reached.cost,
                        Vector::DOWN => entry.down = reached.cost,
                        Vector::LEFT => entry.left = reached.cost,
                        Vector::RIGHT => entry.right = reached.cost,
                        _ => unreachable!(),
                    }
                    counts.set(point, Some(entry));
                }
            }
        }

        counts
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::Size;

    use super::*;

    fn sample_region() -> Region {
        use Tile::*;
        let grid = Grid::new(
            Size {
                width: 5,
                height: 5,
            },
            vec![
                Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Path, Path, Shelter, Crystal,
                Crystal, Path, Crystal, Path, Crystal, Crystal, Path, Path, Shelter, Crystal,
                Crystal, Crystal, Crystal, Crystal, Crystal,
            ],
        );

        Region {
            grid,
            robots: vec![Point { x: 1, y: 1 }, Point { x: 1, y: 3 }],
        }
    }

    fn split_region() -> Region {
        use Tile::*;
        let grid = Grid::new(
            Size {
                width: 7,
                height: 4,
            },
            vec![
                Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Path, Path,
                Crystal, Path, Path, Crystal, Crystal, Shelter, Path, Crystal, Path, Shelter,
                Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Crystal, Crystal,
            ],
        );

        Region {
            grid,
            robots: vec![Point { x: 2, y: 1 }, Point { x: 4, y: 1 }],
        }
    }

    #[test]
    fn parse_extracts_tiles_and_robot_positions() {
        let input = "\
#####
#@.S#
#####";

        let region = Region::parse(input);

        assert_eq!(region.robots, vec![Point { x: 1, y: 1 }]);
        assert_eq!(region.grid[Point { x: 0, y: 0 }], Tile::Crystal);
        assert_eq!(region.grid[Point { x: 1, y: 1 }], Tile::Path);
        assert_eq!(region.grid[Point { x: 2, y: 1 }], Tile::Path);
        assert_eq!(region.grid[Point { x: 3, y: 1 }], Tile::Shelter);
    }

    #[test]
    fn parse_all_splits_regions_on_blank_lines() {
        let input = "\
####
#@S#
####

####
#S@#
####";

        let regions = Region::parse_all(input);

        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].robots, vec![Point { x: 1, y: 1 }]);
        assert_eq!(regions[1].robots, vec![Point { x: 2, y: 1 }]);
    }

    #[test]
    fn robots_returns_starting_positions_slice() {
        let region = sample_region();

        assert_eq!(
            region.robots(),
            &[Point { x: 1, y: 1 }, Point { x: 1, y: 3 }]
        );
    }

    #[test]
    fn shelters_yields_all_shelter_points() {
        let region = sample_region();

        let shelters: Vec<Point> = region.shelters().collect();

        assert_eq!(shelters, vec![Point { x: 3, y: 1 }, Point { x: 3, y: 3 }]);
    }

    #[test]
    fn neighbors_yields_only_walkable_orthogonal_tiles() {
        let region = sample_region();

        let from_corner: Vec<Point> = region.neighbors(Point { x: 1, y: 1 }).collect();
        assert_eq!(from_corner.len(), 2);
        assert!(from_corner.contains(&Point { x: 2, y: 1 }));
        assert!(from_corner.contains(&Point { x: 1, y: 2 }));

        let from_shelter: Vec<Point> = region.neighbors(Point { x: 3, y: 1 }).collect();
        assert_eq!(from_shelter.len(), 2);
        assert!(from_shelter.contains(&Point { x: 2, y: 1 }));
        assert!(from_shelter.contains(&Point { x: 3, y: 2 }));
    }

    #[test]
    fn step_moves_onto_open_tile_or_stays_on_crystal() {
        let region = sample_region();
        let corner = Point { x: 1, y: 1 };

        assert_eq!(region.step(corner, Vector::RIGHT), Point { x: 2, y: 1 });
        assert_eq!(region.step(corner, Vector::DOWN), Point { x: 1, y: 2 });
        assert_eq!(region.step(corner, Vector::UP), corner);
        assert_eq!(region.step(corner, Vector::LEFT), corner);
    }

    #[test]
    fn broadcast_moves_each_robot_independently_and_discards_no_ops() {
        let region = split_region();
        let positions = [Point { x: 2, y: 1 }, Point { x: 4, y: 1 }];

        assert_eq!(
            region.broadcast(&positions, Vector::LEFT),
            Some(vec![Point { x: 1, y: 1 }, Point { x: 4, y: 1 }])
        );

        assert_eq!(region.broadcast(&positions, Vector::UP), None);
    }

    #[test]
    fn all_in_shelters_requires_every_robot_on_a_shelter() {
        let region = split_region();

        assert!(region.all_in_shelters(&[Point { x: 1, y: 2 }, Point { x: 5, y: 2 }]));
        assert!(!region.all_in_shelters(&[Point { x: 1, y: 2 }, Point { x: 4, y: 2 }]));
    }

    #[test]
    fn min_direction_counts_to_shelters_computes_lower_bounds_in_each_pocket() {
        let region = split_region();

        let counts = region.min_direction_counts_to_shelters();

        assert_eq!(
            counts[Point { x: 1, y: 2 }],
            Some(DirectionCounts::default())
        );
        assert_eq!(
            counts[Point { x: 1, y: 1 }],
            Some(DirectionCounts {
                down: 1,
                ..Default::default()
            })
        );
        assert_eq!(
            counts[Point { x: 2, y: 2 }],
            Some(DirectionCounts {
                left: 1,
                ..Default::default()
            })
        );
        assert_eq!(
            counts[Point { x: 2, y: 1 }],
            Some(DirectionCounts {
                down: 1,
                left: 1,
                ..Default::default()
            })
        );

        assert_eq!(
            counts[Point { x: 5, y: 2 }],
            Some(DirectionCounts::default())
        );
        assert_eq!(
            counts[Point { x: 5, y: 1 }],
            Some(DirectionCounts {
                down: 1,
                ..Default::default()
            })
        );
        assert_eq!(
            counts[Point { x: 4, y: 2 }],
            Some(DirectionCounts {
                right: 1,
                ..Default::default()
            })
        );
        assert_eq!(
            counts[Point { x: 4, y: 1 }],
            Some(DirectionCounts {
                down: 1,
                right: 1,
                ..Default::default()
            })
        );

        assert_eq!(counts[Point { x: 3, y: 1 }], None);
    }
}
