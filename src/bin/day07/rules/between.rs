use std::rc::Weak;

use aoc::geometry::Point;

use crate::map::Map;
use crate::rules::Rule;

pub struct BetweenRule {
    pub target_name: String,
    pub a_name: String,
    pub b_name: String,
    pub map: Weak<Map>,
}

impl Rule for BetweenRule {
    fn target_name(&self) -> &str {
        &self.target_name
    }

    fn resolve(&self) -> Option<Point> {
        let map = self.map.upgrade()?;
        let point_a = map.point(&self.a_name)?;
        let point_b = map.point(&self.b_name)?;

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::known::KnownRule;

    #[test]
    fn finds_midpoint_between_two_locations() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(KnownRule {
                    target_name: "Y".to_string(),
                    point: Point { x: 121, y: 464 },
                }),
                Box::new(BetweenRule {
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
    fn returns_none_when_either_reference_is_missing() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(BetweenRule {
                    target_name: "Z1".to_string(),
                    a_name: "X".to_string(),
                    b_name: "MISSING".to_string(),
                    map: map.clone(),
                }),
                Box::new(BetweenRule {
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
