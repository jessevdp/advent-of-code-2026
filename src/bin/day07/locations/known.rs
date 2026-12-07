use aoc::geometry::Point;

use crate::locations::Location;

pub struct KnownLocation {
    pub name: String,
    pub point: Point,
}

impl Location for KnownLocation {
    fn name(&self) -> &str {
        &self.name
    }

    fn point(&self) -> Option<Point> {
        Some(self.point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_known_point() {
        let loc = KnownLocation {
            name: "X".to_string(),
            point: Point { x: 123, y: 456 },
        };

        assert_eq!(loc.name(), "X");
        assert_eq!(loc.point(), Some(Point { x: 123, y: 456 }));
    }
}
