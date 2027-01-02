use std::array;
use std::hash::Hash;

use crate::geometry::{Point, Vector};
use crate::solutions::day10::region::Region;

use super::Fleet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FixedFleet<P, const N: usize> {
    positions: [P; N],
}

impl<P, const N: usize> FixedFleet<P, N>
where
    P: TryFrom<Point>,
{
    pub fn from_slice(points: &[Point]) -> Self {
        assert_eq!(
            points.len(),
            N,
            "expected {N} robot positions, got {}",
            points.len()
        );

        Self {
            positions: array::from_fn(|i| {
                P::try_from(points[i])
                    .ok()
                    .expect("robot position out of range")
            }),
        }
    }
}

impl<P, const N: usize> Fleet for FixedFleet<P, N>
where
    P: Copy + Eq + Hash + Into<Point> + TryFrom<Point>,
{
    fn positions(&self) -> impl Iterator<Item = Point> {
        self.positions.iter().map(|&point| point.into())
    }

    fn broadcast(&self, region: &Region, direction: Vector) -> Option<Self> {
        let mut moved = self.positions;
        let mut changed = false;

        for slot in &mut moved {
            let current = (*slot).into();
            let next = region.step(current, direction);
            if next != current {
                *slot = P::try_from(next).ok().expect("robot position out of range");
                changed = true;
            }
        }

        changed.then_some(Self { positions: moved })
    }
}

#[cfg(test)]
mod tests {
    use crate::solutions::day10::fleet::compact_point::CompactPoint;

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
        let fleet = FixedFleet::<CompactPoint, 2>::from_slice(&[
            Point { x: 2, y: 1 },
            Point { x: 4, y: 1 },
        ]);

        assert_eq!(
            fleet.broadcast(&region, Vector::LEFT),
            Some(FixedFleet::<CompactPoint, 2>::from_slice(&[
                Point { x: 1, y: 1 },
                Point { x: 4, y: 1 },
            ]))
        );
        assert_eq!(fleet.broadcast(&region, Vector::UP), None);
    }

    #[test]
    fn all_in_shelters_requires_every_robot_on_a_shelter() {
        let region = split_region();

        let sheltered = FixedFleet::<CompactPoint, 2>::from_slice(&[
            Point { x: 1, y: 2 },
            Point { x: 5, y: 2 },
        ]);
        let partial = FixedFleet::<CompactPoint, 2>::from_slice(&[
            Point { x: 1, y: 2 },
            Point { x: 4, y: 2 },
        ]);

        assert!(sheltered.all_in_shelters(&region));
        assert!(!partial.all_in_shelters(&region));
    }

    #[test]
    #[should_panic(expected = "expected 2 robot positions, got 1")]
    fn from_slice_panics_on_length_mismatch() {
        let _ = FixedFleet::<Point, 2>::from_slice(&[Point { x: 1, y: 1 }]);
    }
}
