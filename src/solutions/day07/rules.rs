pub mod between;
pub mod known;
pub mod relative;

use std::collections::HashSet;

use crate::geometry::Point;

pub trait Rule {
    fn location_names(&self) -> Vec<&str>;
    fn resolve(&self, name: &str, visited: &HashSet<String>) -> Option<Point>;
}
