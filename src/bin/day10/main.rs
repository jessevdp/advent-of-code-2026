use aoc::runner;

fn main() {
    runner::run(10, part1, part2);
}

fn part1(_input: &str) -> usize {
    todo!()
}

fn part2(_input: &str) -> usize {
    todo!()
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
}
