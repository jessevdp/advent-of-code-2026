mod waypoint_color;

use advent_of_code_2026::read_input;
use waypoint_color::WaypointColor;

fn main() {
    let input = read_input(2);

    let part1result = part1(&input);
    println!("Part 1: {part1result}");
}

fn part1(input: &str) -> u64 {
    let instructions = parse_instructions(input);

    let mut total_distance = 0;
    let mut current_waypoint = WaypointColor::R;

    for instruction in instructions {
        total_distance += current_waypoint.distance_to(instruction);
        current_waypoint = instruction
    }

    total_distance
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
}
