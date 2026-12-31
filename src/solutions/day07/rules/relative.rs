use std::collections::HashSet;
use std::rc::Weak;

use crate::geometry::{Point, Vector};

use crate::solutions::day07::map::Map;
use crate::solutions::day07::rules::Rule;

pub struct RelativeRule {
    pub target_name: String,
    pub reference_name: String,
    pub offset: Vector,
    pub map: Weak<Map>,
}

impl Rule for RelativeRule {
    fn location_names(&self) -> Vec<&str> {
        vec![&self.target_name, &self.reference_name]
    }

    fn resolve(&self, name: &str, visited: &HashSet<String>) -> Option<Point> {
        let map = self.map.upgrade()?;

        if name == self.target_name {
            Some(map.resolve_point(&self.reference_name, visited)? + self.offset)
        } else if name == self.reference_name {
            Some(map.resolve_point(&self.target_name, visited)? - self.offset)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::solutions::day07::rules::known::KnownRule;

    #[test]
    fn offsets_from_reference_location() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Rc::new(RelativeRule {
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
    fn resolves_reference_from_target() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "Y".to_string(),
                    point: Point { x: 121, y: 464 },
                }),
                Rc::new(RelativeRule {
                    target_name: "Y".to_string(),
                    reference_name: "X".to_string(),
                    offset: Vector { dx: -2, dy: 8 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("X"), Some(Point { x: 123, y: 456 }));
    }

    #[test]
    fn returns_none_when_reference_is_missing() {
        let map = Map::build(|map| {
            vec![Rc::new(RelativeRule {
                target_name: "Y".to_string(),
                reference_name: "MISSING".to_string(),
                offset: Vector { dx: -2, dy: 8 },
                map: map.clone(),
            })]
        });

        assert_eq!(map.point("Y"), None);
    }
}
