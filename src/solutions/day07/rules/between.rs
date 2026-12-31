use std::collections::HashSet;
use std::rc::Weak;

use crate::geometry::Point;

use crate::solutions::day07::map::Map;
use crate::solutions::day07::rules::Rule;

pub struct BetweenRule {
    pub target_name: String,
    pub a_name: String,
    pub b_name: String,
    pub map: Weak<Map>,
}

impl Rule for BetweenRule {
    fn location_names(&self) -> Vec<&str> {
        vec![&self.target_name, &self.a_name, &self.b_name]
    }

    fn resolve(&self, name: &str, visited: &HashSet<String>) -> Option<Point> {
        let map = self.map.upgrade()?;

        if name == self.target_name {
            self.resolve_midpoint(&map, visited)
        } else if name == self.a_name {
            self.resolve_endpoint(&map, &self.b_name, visited)
        } else if name == self.b_name {
            self.resolve_endpoint(&map, &self.a_name, visited)
        } else {
            None
        }
    }
}

impl BetweenRule {
    fn resolve_midpoint(&self, map: &Map, visited: &HashSet<String>) -> Option<Point> {
        let point_a = map.resolve_point(&self.a_name, visited)?;
        let point_b = map.resolve_point(&self.b_name, visited)?;

        let min_x = point_a.x.min(point_b.x);
        let max_x = point_a.x.max(point_b.x);
        let min_y = point_a.y.min(point_b.y);
        let max_y = point_a.y.max(point_b.y);

        let delta_x = max_x - min_x;
        let delta_y = max_y - min_y;

        assert_eq!(
            delta_x % 2,
            0,
            "point {} delta_x ({delta_x}) not cleanly divisible by 2",
            self.target_name
        );
        assert_eq!(
            delta_y % 2,
            0,
            "point {} delta_y ({delta_y}) not cleanly divisible by 2",
            self.target_name
        );

        Some(Point {
            x: min_x + (delta_x / 2),
            y: min_y + (delta_y / 2),
        })
    }

    fn resolve_endpoint(
        &self,
        map: &Map,
        other_name: &str,
        visited: &HashSet<String>,
    ) -> Option<Point> {
        let midpoint = map.resolve_point(&self.target_name, visited)?;
        let other = map.resolve_point(other_name, visited)?;
        Some(midpoint + (midpoint - other))
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::solutions::day07::rules::known::KnownRule;

    #[test]
    fn finds_midpoint_between_two_locations() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Rc::new(KnownRule {
                    target_name: "Y".to_string(),
                    point: Point { x: 121, y: 464 },
                }),
                Rc::new(BetweenRule {
                    target_name: "Z".to_string(),
                    a_name: "X".to_string(),
                    b_name: "Y".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Z"), Some(Point { x: 122, y: 460 }));
    }

    #[test]
    fn finds_first_endpoint_from_midpoint_and_second() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "Z".to_string(),
                    point: Point { x: 122, y: 460 },
                }),
                Rc::new(KnownRule {
                    target_name: "Y".to_string(),
                    point: Point { x: 121, y: 464 },
                }),
                Rc::new(BetweenRule {
                    target_name: "Z".to_string(),
                    a_name: "X".to_string(),
                    b_name: "Y".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("X"), Some(Point { x: 123, y: 456 }));
    }

    #[test]
    fn finds_second_endpoint_from_midpoint_and_first() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "Z".to_string(),
                    point: Point { x: 122, y: 460 },
                }),
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Rc::new(BetweenRule {
                    target_name: "Z".to_string(),
                    a_name: "X".to_string(),
                    b_name: "Y".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Y"), Some(Point { x: 121, y: 464 }));
    }

    #[test]
    fn returns_none_when_fewer_than_two_locations_are_known() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Rc::new(BetweenRule {
                    target_name: "Z1".to_string(),
                    a_name: "X".to_string(),
                    b_name: "MISSING".to_string(),
                    map: map.clone(),
                }),
                Rc::new(BetweenRule {
                    target_name: "Z2".to_string(),
                    a_name: "MISSING".to_string(),
                    b_name: "X".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Z1"), None);
        assert_eq!(map.point("Z2"), None);
    }
}
