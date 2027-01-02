pub mod compact_point;
pub mod dynamic;
pub mod fixed;

use std::hash::Hash;

use crate::geometry::{Point, Vector};

use super::region::Region;

pub trait Fleet: Sized + Eq + Hash {
    fn positions(&self) -> impl Iterator<Item = Point>;

    fn broadcast(&self, region: &Region, direction: Vector) -> Option<Self>;

    fn all_in_shelters(&self, region: &Region) -> bool {
        self.positions().all(|point| region.is_shelter(point))
    }
}
