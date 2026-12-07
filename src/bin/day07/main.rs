mod locations;
mod map;

use aoc::runner;

use std::rc::Rc;

use regex::Regex;

use aoc::geometry::{Point, Vector};

use locations::Location;
use locations::between::BetweenLocation;
use locations::known::KnownLocation;
use locations::relative::RelativeLocation;
use map::Map;

fn main() {
    runner::run(7, part1, part2);
}

fn part1(input: &str) -> String {
    let map = parse(input);
    let point = map.get("SHOVEL").unwrap().point();
    format!("{},{}", point.x, point.y)
}

fn part2(_input: &str) -> String {
    todo!()
}

fn parse(input: &str) -> Rc<Map> {
    let known_re = Regex::new(r"^(?<name>[A-Z]+) is at (?<x>-?\d+),(?<y>-?\d+)$").unwrap();
    let relative_re =
        Regex::new(r"^(?<name>[A-Z]+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<ref>[A-Z]+)$")
            .unwrap();
    let between_re =
        Regex::new(r"^(?<name>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)$").unwrap();

    Map::build(|map| {
        input
            .lines()
            .map(|line| -> Box<dyn Location> {
                if let Some(caps) = known_re.captures(line) {
                    let name = caps["name"].to_string();
                    let x: isize = caps["x"].parse().unwrap();
                    let y: isize = caps["y"].parse().unwrap();

                    Box::new(KnownLocation {
                        name,
                        point: Point { x, y },
                    })
                } else if let Some(caps) = relative_re.captures(line) {
                    let name = caps["name"].to_string();
                    let reference_location_name = caps["ref"].to_string();
                    let dx = caps["dx"].parse().unwrap();
                    let dy = caps["dy"].parse().unwrap();

                    Box::new(RelativeLocation {
                        name,
                        reference_location_name,
                        offset: Vector { dx, dy },
                        map: map.clone(),
                    })
                } else if let Some(caps) = between_re.captures(line) {
                    let name = caps["name"].to_string();
                    let a = caps["a"].to_string();
                    let b = caps["b"].to_string();

                    Box::new(BetweenLocation {
                        name,
                        a,
                        b,
                        map: map.clone(),
                    })
                } else {
                    panic!("unknown instruction: {line:?}");
                }
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }
}
