pub mod between;
pub mod known;
pub mod relative;

use aoc::geometry::Point;

pub trait Location {
    fn name(&self) -> &str;
    fn point(&self) -> Option<Point>;
}
