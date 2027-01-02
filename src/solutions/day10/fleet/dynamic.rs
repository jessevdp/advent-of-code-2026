use std::hash::Hash;

use crate::geometry::{Point, Vector};
use crate::solutions::day10::region::Region;

use super::Fleet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DynamicFleet<P> {
    positions: Vec<P>,
}

impl<P> DynamicFleet<P>
where
    P: TryFrom<Point>,
{
    pub fn from_slice(points: &[Point]) -> Self {
        Self {
            positions: points
                .iter()
                .map(|&point| {
                    P::try_from(point)
                        .ok()
                        .expect("robot position out of range")
                })
                .collect(),
        }
    }
}

impl<P> Fleet for DynamicFleet<P>
where
    P: Copy + Eq + Hash + Into<Point> + TryFrom<Point>,
{
    fn positions(&self) -> impl Iterator<Item = Point> {
        self.positions.iter().map(|&point| point.into())
    }

    fn broadcast(&self, region: &Region, direction: Vector) -> Option<Self> {
        let mut moved = Vec::with_capacity(self.positions.len());
        let mut changed = false;

        for &slot in &self.positions {
            let current = slot.into();
            let next = region.step(current, direction);
            if next != current {
                changed = true;
            }
            moved.push(P::try_from(next).ok().expect("robot position out of range"));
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
        let fleet =
            DynamicFleet::<Point>::from_slice(&[Point { x: 2, y: 1 }, Point { x: 4, y: 1 }]);

        assert_eq!(
            fleet.broadcast(&region, Vector::LEFT),
            Some(DynamicFleet::<Point>::from_slice(&[
                Point { x: 1, y: 1 },
                Point { x: 4, y: 1 },
            ]))
        );
        assert_eq!(fleet.broadcast(&region, Vector::UP), None);
    }

    #[test]
    fn all_in_shelters_requires_every_robot_on_a_shelter() {
        let region = split_region();

        let sheltered =
            DynamicFleet::<Point>::from_slice(&[Point { x: 1, y: 2 }, Point { x: 5, y: 2 }]);
        let partial =
            DynamicFleet::<Point>::from_slice(&[Point { x: 1, y: 2 }, Point { x: 4, y: 2 }]);

        assert!(sheltered.all_in_shelters(&region));
        assert!(!partial.all_in_shelters(&region));
    }
}
