use std::rc::Weak;

use aoc::geometry::{Point, Vector};

use crate::locations::Location;
use crate::map::Map;

pub struct RelativeLocation {
    pub name: String,
    pub reference_location_name: String,
    pub offset: Vector,
    pub map: Weak<Map>,
}

impl Location for RelativeLocation {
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
    fn offsets_from_reference_location() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(RelativeLocation {
                    name: "Y".to_string(),
                    reference_location_name: "X".to_string(),
                    offset: Vector { dx: -2, dy: 8 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.get("Y").unwrap().point(), Point { x: 121, y: 464 });
    }
}
