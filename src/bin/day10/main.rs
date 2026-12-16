mod region;

use region::{DirectionCounts, Region};

use aoc::geometry::Vector;
use aoc::runner;

fn main() {
    runner::run(10, part1, part2);
}

pub fn part1(input: &str) -> usize {
    Region::parse_all(input)
        .iter()
        .map(|region| {
            region
                .robots()
                .iter()
                .map(|&robot| {
                    aoc::pathfinding::shortest_path(
                        robot,
                        |&point| region.neighbors(point).map(|p| (p, 1)),
                        |&point| region.is_shelter(point),
                    )
                    .unwrap()
                    .cost()
                })
                .sum::<usize>()
        })
        .product()
}

fn solve_part2_region(region: &Region) -> (usize, usize) {
    let min_counts = region.min_direction_counts_to_shelters();
    let start: Vec<_> = region.robots().to_vec();
    let mut expanded = 0;

    let path = aoc::pathfinding::shortest_path_with_heuristic(
        start,
        |robots| {
            expanded += 1;
            [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
                .map(|direction| {
                    let positions = region.broadcast(robots, direction)?;
                    Some((positions, 1))
                })
                .into_iter()
                .flatten()
        },
        |robots| {
            robots
                .iter()
                .map(|&point| min_counts[point].unwrap())
                .fold(DirectionCounts::default(), DirectionCounts::max)
                .total()
        },
        |robots| region.all_in_shelters(robots),
    )
    .unwrap();

    (path.cost(), expanded)
}

pub fn part2(input: &str) -> usize {
    Region::parse_all(input)
        .iter()
        .map(|region| solve_part2_region(region).0)
        .product()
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

    #[test]
    #[ignore]
    fn part2_stats() {
        let input = aoc::input::read(10);
        let regions = Region::parse_all(&input);
        let mut total_expanded = 0;
        let mut product = 1;
        let total_start = std::time::Instant::now();

        for (i, region) in regions.iter().enumerate() {
            let start = std::time::Instant::now();
            let (cost, expanded) = solve_part2_region(region);
            let elapsed = start.elapsed();

            println!(
                "Region {} ({:2} robots): cost={:3}, expanded={:7}, time={:>9.2?}",
                i + 1,
                region.robots().len(),
                cost,
                expanded,
                elapsed
            );
            total_expanded += expanded;
            product *= cost;
        }

        println!(
            "Total: product={product}, expanded={total_expanded}, time={:.2?}",
            total_start.elapsed()
        );
        assert_eq!(product, 1345225728);
    }
}
