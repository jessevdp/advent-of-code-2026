use std::rc::Weak;

use aoc::geometry::Point;

use crate::locations::Location;
use crate::map::Map;

pub struct BetweenLocation {
    pub name: String,
    pub a: String,
    pub b: String,
    pub map: Weak<Map>,
}

impl Location for BetweenLocation {
    fn name(&self) -> &str {
        todo!()
    }

    fn point(&self) -> Point {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locations::known::KnownLocation;

    #[test]
    fn finds_midpoint_between_two_locations() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(KnownLocation {
                    name: "Y".to_string(),
                    point: Point { x: 121, y: 464 },
                }),
                Box::new(BetweenLocation {
                    name: "Z".to_string(),
                    a: "X".to_string(),
                    b: "Y".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.get("Z").unwrap().point(), Point { x: 122, y: 460 });
    }
}
