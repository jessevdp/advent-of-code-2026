use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use crate::geometry::Point;

use crate::solutions::day07::rules::Rule;

pub struct Map {
    rules: HashMap<String, Vec<Rc<dyn Rule>>>,
}

impl Map {
    pub fn build(f: impl FnOnce(&Weak<Map>) -> Vec<Rc<dyn Rule>>) -> Rc<Self> {
        Rc::new_cyclic(|weak| {
            let mut rules: HashMap<String, Vec<Rc<dyn Rule>>> = HashMap::new();
            for rule in f(weak) {
                for name in rule.location_names() {
                    rules
                        .entry(name.to_string())
                        .or_default()
                        .push(Rc::clone(&rule));
                }
            }

            Self { rules }
        })
    }

    pub fn point(&self, name: &str) -> Option<Point> {
        self.resolve_point(name, &HashSet::new())
    }

    pub fn resolve_point(&self, name: &str, visited: &HashSet<String>) -> Option<Point> {
        if visited.contains(name) {
            return None;
        }

        let mut next_visited = visited.clone();
        next_visited.insert(name.to_string());

        let rules = self.rules.get(name)?;
        let resolved: Vec<Point> = rules
            .iter()
            .filter_map(|rule| rule.resolve(name, &next_visited))
            .collect();

        match resolved.as_slice() {
            [] => None,
            [point] => Some(*point),
            _ => panic!("multiple rules resolved for {name}: {resolved:?}"),
        }
    }

    #[allow(dead_code)]
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.rules.keys().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::Vector;

    use super::*;
    use crate::solutions::day07::rules::known::KnownRule;
    use crate::solutions::day07::rules::relative::RelativeRule;

    #[test]
    fn point_resolves_location_by_name() {
        let map = Map::build(|_| {
            vec![Rc::new(KnownRule {
                target_name: "X".to_string(),
                point: Point { x: 123, y: 456 },
            })]
        });

        assert_eq!(map.point("X"), Some(Point { x: 123, y: 456 }));
    }

    #[test]
    fn point_returns_none_for_missing_location() {
        let map = Map::build(|_| vec![]);

        assert_eq!(map.point("MISSING"), None);
    }

    #[test]
    fn point_returns_none_when_no_rules_resolve() {
        let map = Map::build(|map| {
            vec![
                Rc::new(RelativeRule {
                    target_name: "Y".to_string(),
                    reference_name: "MISSING_A".to_string(),
                    offset: Vector { dx: 1, dy: 2 },
                    map: map.clone(),
                }),
                Rc::new(RelativeRule {
                    target_name: "Y".to_string(),
                    reference_name: "MISSING_B".to_string(),
                    offset: Vector { dx: 3, dy: 4 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("Y"), None);
    }

    #[test]
    fn point_resolves_when_one_of_multiple_rules_succeeds() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 123, y: 456 },
                }),
                Rc::new(RelativeRule {
                    target_name: "Y".to_string(),
                    reference_name: "MISSING".to_string(),
                    offset: Vector { dx: 0, dy: 0 },
                    map: map.clone(),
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
    #[should_panic(expected = "multiple rules resolved for X")]
    fn point_panics_when_multiple_rules_resolve() {
        let map = Map::build(|_| {
            vec![
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 1, y: 2 },
                }),
                Rc::new(KnownRule {
                    target_name: "X".to_string(),
                    point: Point { x: 3, y: 4 },
                }),
            ]
        });

        let _ = map.point("X");
    }

    #[test]
    fn point_returns_none_on_cycle() {
        let map = Map::build(|map| {
            vec![
                Rc::new(RelativeRule {
                    target_name: "A".to_string(),
                    reference_name: "B".to_string(),
                    offset: Vector { dx: 1, dy: 0 },
                    map: map.clone(),
                }),
                Rc::new(RelativeRule {
                    target_name: "B".to_string(),
                    reference_name: "A".to_string(),
                    offset: Vector { dx: -1, dy: 0 },
                    map: map.clone(),
                }),
            ]
        });

        assert_eq!(map.point("A"), None);
    }

    #[test]
    fn names_includes_all_referenced_location_names() {
        let map = Map::build(|map| {
            vec![
                Rc::new(KnownRule {
                    target_name: "A".to_string(),
                    point: Point { x: 1, y: 2 },
                }),
                Rc::new(RelativeRule {
                    target_name: "B".to_string(),
                    reference_name: "C".to_string(),
                    offset: Vector { dx: 1, dy: 1 },
                    map: map.clone(),
                }),
            ]
        });

        let mut names: Vec<&str> = map.names().collect();
        names.sort();
        assert_eq!(names, vec!["A", "B", "C"]);
    }
}
