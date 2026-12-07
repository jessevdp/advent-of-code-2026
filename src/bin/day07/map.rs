use std::collections::HashMap;
use std::rc::{Rc, Weak};

use aoc::geometry::Point;

use crate::locations::Location;

pub struct Map {
    locations: HashMap<String, Vec<Box<dyn Location>>>,
}

impl Map {
    pub fn build(f: impl FnOnce(&Weak<Map>) -> Vec<Box<dyn Location>>) -> Rc<Self> {
        Rc::new_cyclic(|weak| {
            let mut locations: HashMap<String, Vec<Box<dyn Location>>> = HashMap::new();
            for loc in f(weak) {
                locations
                    .entry(loc.name().to_string())
                    .or_default()
                    .push(loc);
            }

            Self { locations }
        })
    }

    pub fn point(&self, name: &str) -> Option<Point> {
        let defs = self.locations.get(name)?;
        let resolved: Vec<Point> = defs.iter().filter_map(|loc| loc.point()).collect();

        match resolved.as_slice() {
            [] => None,
            [point] => Some(*point),
            _ => panic!("multiple definitions resolved for {name}: {resolved:?}"),
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.locations.keys().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use aoc::geometry::Vector;

    use super::*;
    use crate::locations::known::KnownLocation;
    use crate::locations::relative::RelativeLocation;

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

    #[test]
    fn point_returns_none_when_no_definitions_resolve() {
        let map = Map::build(|map| {
            vec![
                Box::new(RelativeLocation {
                    name: "Y".to_string(),
                    reference_location_name: "MISSING_A".to_string(),
                    offset: Vector { dx: 1, dy: 2 },
                    map: map.clone(),
                }),
                Box::new(RelativeLocation {
                    name: "Y".to_string(),
                    reference_location_name: "MISSING_B".to_string(),
                    offset: Vector { dx: 3, dy: 4 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Y"), None);
    }

    #[test]
    fn point_resolves_when_one_of_multiple_definitions_succeeds() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(RelativeLocation {
                    name: "Y".to_string(),
                    reference_location_name: "MISSING".to_string(),
                    offset: Vector { dx: 0, dy: 0 },
                    map: map.clone(),
                }),
                Box::new(RelativeLocation {
                    name: "Y".to_string(),
                    reference_location_name: "X".to_string(),
                    offset: Vector { dx: -2, dy: 8 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Y"), Some(Point { x: 121, y: 464 }));
    }

    #[test]
    #[should_panic(expected = "multiple definitions resolved for X")]
    fn point_panics_when_multiple_definitions_resolve() {
        let map = Map::build(|_| {
            vec![
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 1, y: 2 },
                }),
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 3, y: 4 },
                }),
            ]
        });

        let _ = map.point("X");
    }

    #[test]
    fn names_returns_unique_location_names() {
        let map = Map::build(|_| {
            vec![
                Box::new(KnownLocation {
                    name: "A".to_string(),
                    point: Point { x: 1, y: 2 },
                }),
                Box::new(KnownLocation {
                    name: "A".to_string(),
                    point: Point { x: 3, y: 4 },
                }),
                Box::new(KnownLocation {
                    name: "B".to_string(),
                    point: Point { x: 5, y: 6 },
                }),
            ]
        });

        let mut names: Vec<&str> = map.names().collect();
        names.sort();
        assert_eq!(names, vec!["A", "B"]);
    }
}
