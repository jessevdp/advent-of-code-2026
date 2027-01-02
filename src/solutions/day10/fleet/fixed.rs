use std::array;

use crate::geometry::{Point, Vector};
use crate::solutions::day10::region::Region;

use super::Fleet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FixedFleet<const N: usize> {
    positions: [Point; N],
}

impl<const N: usize> FixedFleet<N> {
    pub fn from_slice(points: &[Point]) -> Self {
        assert_eq!(
            points.len(),
            N,
            "expected {N} robot positions, got {}",
            points.len()
        );

        Self {
            positions: array::from_fn(|i| points[i]),
        }
    }
}

impl<const N: usize> Fleet for FixedFleet<N> {
    fn positions(&self) -> impl Iterator<Item = Point> {
        self.positions.iter().copied()
    }

    fn broadcast(&self, region: &Region, direction: Vector) -> Option<Self> {
        let mut moved = self.positions;
        let mut changed = false;

        for slot in &mut moved {
            let next = region.step(*slot, direction);
            if next != *slot {
                *slot = next;
                changed = true;
            }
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
        let fleet = FixedFleet::<2>::from_slice(&[Point { x: 2, y: 1 }, Point { x: 4, y: 1 }]);

        assert_eq!(
            fleet.broadcast(&region, Vector::LEFT),
            Some(FixedFleet::<2>::from_slice(&[
                Point { x: 1, y: 1 },
                Point { x: 4, y: 1 },
            ]))
        );
        assert_eq!(fleet.broadcast(&region, Vector::UP), None);
    }

    #[test]
    fn all_in_shelters_requires_every_robot_on_a_shelter() {
        let region = split_region();

        let sheltered = FixedFleet::<2>::from_slice(&[Point { x: 1, y: 2 }, Point { x: 5, y: 2 }]);
        let partial = FixedFleet::<2>::from_slice(&[Point { x: 1, y: 2 }, Point { x: 4, y: 2 }]);

        assert!(sheltered.all_in_shelters(&region));
        assert!(!partial.all_in_shelters(&region));
    }

    #[test]
    #[should_panic(expected = "expected 2 robot positions, got 1")]
    fn from_slice_panics_on_length_mismatch() {
        let _ = FixedFleet::<2>::from_slice(&[Point { x: 1, y: 1 }]);
    }
}
