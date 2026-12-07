use std::collections::HashMap;
use std::rc::{Rc, Weak};

use aoc::geometry::Point;

use crate::locations::Location;

pub struct Map {
    locations: HashMap<String, Box<dyn Location>>,
}

impl Map {
    pub fn build(f: impl FnOnce(&Weak<Map>) -> Vec<Box<dyn Location>>) -> Rc<Self> {
        Rc::new_cyclic(|weak| {
            let locations = f(weak)
                .into_iter()
                .map(|loc| (loc.name().to_string(), loc))
                .collect();

            Self { locations }
        })
    }

    pub fn point(&self, name: &str) -> Option<Point> {
        self.locations.get(name)?.point()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locations::known::KnownLocation;

    #[test]
    fn point_resolves_location_by_name() {
        let map = Map::build(|_| {
            vec![Box::new(KnownLocation {
                name: "X".to_string(),
                point: Point { x: 123, y: 456 },
            })]
        });

        assert_eq!(map.point("X"), Some(Point { x: 123, y: 456 }));
    }

    #[test]
    fn point_returns_none_for_missing_location() {
        let map = Map::build(|_| vec![]);

        assert_eq!(map.point("MISSING"), None);
    }
}
