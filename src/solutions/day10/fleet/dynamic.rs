use crate::geometry::{Point, Vector};
use crate::solutions::day10::region::Region;

use super::Fleet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DynamicFleet {
    positions: Vec<Point>,
}

impl DynamicFleet {
    pub fn from_slice(points: &[Point]) -> Self {
        Self {
            positions: points.to_vec(),
        }
    }
}

impl Fleet for DynamicFleet {
    fn positions(&self) -> impl Iterator<Item = Point> {
        self.positions.iter().copied()
    }

    fn broadcast(&self, region: &Region, direction: Vector) -> Option<Self> {
        let mut moved = Vec::with_capacity(self.positions.len());
        let mut changed = false;

        for &point in &self.positions {
            let next = region.step(point, direction);
            if next != point {
                changed = true;
            }
            moved.push(next);
        }

        changed.then_some(Self { positions: moved })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split_region() -> Region {
        Region::parse(
            "\
#######
#..#..#
#S.#.S#
#######",
        )
    }

    #[test]
    fn broadcast_moves_each_robot_independently_and_discards_no_ops() {
        let region = split_region();
        let fleet = DynamicFleet::from_slice(&[Point { x: 2, y: 1 }, Point { x: 4, y: 1 }]);

        assert_eq!(
            fleet.broadcast(&region, Vector::LEFT),
            Some(DynamicFleet::from_slice(&[
                Point { x: 1, y: 1 },
                Point { x: 4, y: 1 },
            ]))
        );
        assert_eq!(fleet.broadcast(&region, Vector::UP), None);
    }

    #[test]
    fn all_in_shelters_requires_every_robot_on_a_shelter() {
        let region = split_region();

        let sheltered = DynamicFleet::from_slice(&[Point { x: 1, y: 2 }, Point { x: 5, y: 2 }]);
        let partial = DynamicFleet::from_slice(&[Point { x: 1, y: 2 }, Point { x: 4, y: 2 }]);

        assert!(sheltered.all_in_shelters(&region));
        assert!(!partial.all_in_shelters(&region));
    }
}
