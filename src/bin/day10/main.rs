mod region;

use region::Region;

use aoc::geometry::Vector;
use aoc::runner;

fn main() {
    runner::run(10, part1, part2);
}

pub fn part1(input: &str) -> usize {
    let regions = Region::parse_all(input);
    let mut instruction_counts = Vec::<usize>::new();

    for region in regions {
        let distances_to_shelters = region.distances_to_shelters();
        instruction_counts.push(
            region
                .robots()
                .iter()
                .map(|&robot_point| distances_to_shelters[robot_point].unwrap())
                .sum(),
        );
    }

    instruction_counts.into_iter().product()
}

pub fn part2(input: &str) -> usize {
    let regions = Region::parse_all(input);
    let mut instruction_counts = Vec::<usize>::new();

    for region in regions {
        let distances_to_shelters = region.distances_to_shelters();
        let start: Vec<_> = region.robots().to_vec();

        let path = aoc::pathfinding::shortest_path_with_heuristic(
            start,
            |robots| {
                [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
                    .into_iter()
                    .filter_map(|direction| {
                        let positions = region.broadcast(robots, direction)?;
                        Some((positions, 1))
                    })
                    .collect::<Vec<_>>()
            },
            |robots| {
                robots
                    .iter()
                    .map(|&point| distances_to_shelters[point].unwrap())
                    .max()
                    .unwrap()
            },
            |robots| region.all_in_shelters(robots),
        )
        .unwrap();

        instruction_counts.push(path.cost())
    }

    instruction_counts.into_iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const REGION_2: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const REGION_3: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_matches_region_1() {
        assert_eq!(part1(REGION_1), 28);
    }

    #[test]
    fn part1_matches_region_2() {
        assert_eq!(part1(REGION_2), 36);
    }

    #[test]
    fn part1_matches_region_3() {
        assert_eq!(part1(REGION_3), 48);
    }

    #[test]
    fn part1_matches_example() {
        let example = format!("{REGION_1}\n\n{REGION_2}\n\n{REGION_3}");
        assert_eq!(part1(&example), 48384);
    }

    #[test]
    fn part2_matches_region_1() {
        assert_eq!(part2(REGION_1), 21);
    }

    #[test]
    fn part2_matches_region_2() {
        assert_eq!(part2(REGION_2), 16);
    }

    #[test]
    fn part2_matches_region_3() {
        assert_eq!(part2(REGION_3), 34);
    }

    #[test]
    fn part2_matches_example() {
        let example = format!("{REGION_1}\n\n{REGION_2}\n\n{REGION_3}");
        assert_eq!(part2(&example), 11424);
    }
}
