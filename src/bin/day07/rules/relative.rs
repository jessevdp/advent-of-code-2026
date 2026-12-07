use std::rc::Weak;

use aoc::geometry::{Point, Vector};

use crate::map::Map;
use crate::rules::Rule;

pub struct RelativeRule {
    pub target_name: String,
    pub reference_name: String,
    pub offset: Vector,
    pub map: Weak<Map>,
}

impl Rule for RelativeRule {
    fn target_name(&self) -> &str {
        &self.target_name
    }

    fn resolve(&self) -> Option<Point> {
        let map = self.map.upgrade()?;
        Some(map.point(&self.reference_name)? + self.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::known::KnownRule;

    #[test]
    fn offsets_from_reference_location() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(RelativeRule {
                    target_name: "Y".to_string(),
                    reference_name: "X".to_string(),
                    offset: Vector { dx: -2, dy: 8 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Y"), Some(Point { x: 121, y: 464 }));
    }

    #[test]
    fn returns_none_when_reference_is_missing() {
        let map = Map::build(|map| {
            vec![Box::new(RelativeRule {
                target_name: "Y".to_string(),
                reference_name: "MISSING".to_string(),
                offset: Vector { dx: -2, dy: 8 },
                map: map.clone(),
            })]
        });

        assert_eq!(map.point("Y"), None);
    }
}
