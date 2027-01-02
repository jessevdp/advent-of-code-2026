mod fleet;
mod region;

use std::hash::Hash;

use fleet::Fleet;
use fleet::compact_point::CompactPoint;
use fleet::dynamic::DynamicFleet;
use fleet::fixed::FixedFleet;
use region::{DirectionCounts, Region};

use crate::geometry::{Point, Vector};

pub fn part1(input: &str) -> usize {
    Region::parse_all(input)
        .iter()
        .map(|region| {
            region
                .robots()
                .iter()
                .map(|&robot| {
                    crate::pathfinding::unweighted(robot, |&point| region.neighbors(point))
                        .shortest_cost(|&point| region.is_shelter(point))
                        .unwrap()
                        .cost
                })
                .sum::<usize>()
        })
        .product()
}

macro_rules! try_fixed_fleet {
    ($region:expr, $robots:expr, $point:ty, [$($n:literal),+]) => {
        match $robots.len() {
            $($n => Some(solve_part2_region_with(
                $region,
                FixedFleet::<$point, $n>::from_slice($robots),
            )),)+
            _ => None,
        }
    };
}

fn solve_part2_region_with<F: Fleet>(region: &Region, start: F) -> (usize, usize) {
    let min_counts = region.min_direction_counts_to_shelters();
    let mut expanded = 0;

    let reached = crate::pathfinding::unweighted(start, |robots| {
        expanded += 1;
        [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
            .map(|direction| robots.broadcast(region, direction))
            .into_iter()
            .flatten()
    })
    .heuristic(|robots| {
        robots
            .positions()
            .map(|point| min_counts[point].unwrap())
            .fold(DirectionCounts::default(), DirectionCounts::max)
            .total()
    })
    .shortest_cost(|robots| robots.all_in_shelters(region))
    .unwrap();

    (reached.cost, expanded)
}

fn solve_part2_region_as<P>(region: &Region) -> (usize, usize)
where
    P: Copy + Eq + Hash + Into<Point> + TryFrom<Point>,
{
    let robots = region.robots();
    try_fixed_fleet!(region, robots, P, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])
        .unwrap_or_else(|| solve_part2_region_with(region, DynamicFleet::<P>::from_slice(robots)))
}

fn solve_part2_region(region: &Region) -> (usize, usize) {
    if CompactPoint::fits(region.size()) {
        solve_part2_region_as::<CompactPoint>(region)
    } else {
        solve_part2_region_as::<Point>(region)
    }
}

pub fn part2(input: &str) -> usize {
    let regions = Region::parse_all(input);

    std::thread::scope(|scope| {
        let handles: Vec<_> = regions
            .iter()
            .map(|region| scope.spawn(move || solve_part2_region(region).0))
            .collect();

        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .product()
    })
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
        let input = crate::input::read(10);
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
