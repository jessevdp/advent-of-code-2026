use aoc::geometry::Point;

use crate::rules::Rule;

pub struct KnownRule {
    pub target_name: String,
    pub point: Point,
}

impl Rule for KnownRule {
    fn target_name(&self) -> &str {
        &self.target_name
    }

    fn resolve(&self) -> Option<Point> {
        Some(self.point)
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

        assert_eq!(rule.target_name(), "X");
        assert_eq!(rule.resolve(), Some(Point { x: 123, y: 456 }));
    }
}
