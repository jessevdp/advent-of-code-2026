use std::collections::HashSet;

use crate::geometry::Point;

use crate::solutions::day07::rules::Rule;

pub struct KnownRule {
    pub target_name: String,
    pub point: Point,
}

impl Rule for KnownRule {
    fn location_names(&self) -> Vec<&str> {
        vec![&self.target_name]
    }

    fn resolve(&self, name: &str, _visited: &HashSet<String>) -> Option<Point> {
        if name == self.target_name {
            Some(self.point)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_point() {
        let rule = KnownRule {
            target_name: "X".to_string(),
            point: Point { x: 123, y: 456 },
        };

        assert_eq!(rule.location_names(), vec!["X"]);
        assert_eq!(
            rule.resolve("X", &HashSet::new()),
            Some(Point { x: 123, y: 456 })
        );
    }

    #[test]
    fn returns_none_for_unrelated_name() {
        let rule = KnownRule {
            target_name: "X".to_string(),
            point: Point { x: 123, y: 456 },
        };

        assert_eq!(rule.resolve("OTHER", &HashSet::new()), None);
    }
}
