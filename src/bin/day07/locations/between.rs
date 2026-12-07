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
        &self.name
    }

    fn point(&self) -> Option<Point> {
        let map = self.map.upgrade()?;
        let point_a = map.point(&self.a)?;
        let point_b = map.point(&self.b)?;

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
            self.name
        );
        assert_eq!(
            delta_y % 2,
            0,
            "point {} delta_y ({delta_y}) not cleanly divisible by 2",
            self.name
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

        assert_eq!(map.point("Z"), Some(Point { x: 122, y: 460 }));
    }

    #[test]
    fn returns_none_when_either_reference_is_missing() {
        let map = Map::build(|map| {
            vec![
                Box::new(KnownLocation {
                    name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Box::new(BetweenLocation {
                    name: "Z1".to_string(),
                    a: "X".to_string(),
                    b: "MISSING".to_string(),
                    map: map.clone(),
                }),
                Box::new(BetweenLocation {
                    name: "Z2".to_string(),
                    a: "MISSING".to_string(),
                    b: "X".to_string(),
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Z1"), None);
        assert_eq!(map.point("Z2"), None);
    }
}
