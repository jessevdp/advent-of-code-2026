mod waypoint_color;

use std::cmp::Reverse;

use advent_of_code_2026::read_input;
use waypoint_color::WaypointColor;

fn main() {
    let input = read_input(2);

    let part1result = part1(&input);
    println!("Part 1: {part1result}");

    let part2result = part2(&input);
    println!("Part 2: {part2result}");
}

fn part1(input: &str) -> u64 {
    let instructions = parse_instructions(input);
    calculate_distance(instructions)
}

fn part2(input: &str) -> u64 {
    let mut instructions = parse_instructions(input);
    instructions.sort_by_key(|color| Reverse(color.index()));
    calculate_distance(instructions)
}

fn parse_instructions(input: &str) -> Vec<WaypointColor> {
    input
        .trim()
        .chars()
        .map(|c| {
            WaypointColor::from_char(c)
                .ok_or(())
                .map_err(|_| format!("unknown waypoint color: {}", c.escape_default()))
                .unwrap()
        })
        .collect()
}

fn calculate_distance(instructions: Vec<WaypointColor>) -> u64 {
    let mut total_distance = 0;
    let mut current_waypoint = WaypointColor::R;

    for instruction in instructions {
        total_distance += current_waypoint.distance_to(instruction);
        current_waypoint = instruction
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_matches_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part_2_matches_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
