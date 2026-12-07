pub mod between;
pub mod known;
pub mod relative;

use aoc::geometry::Point;

pub trait Rule {
    fn target_name(&self) -> &str;
    fn resolve(&self) -> Option<Point>;
}
