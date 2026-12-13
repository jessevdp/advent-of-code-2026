mod mainboard;

use mainboard::Mainboard;

use aoc::runner;

fn main() {
    runner::run(9, part1, part2);
}

fn part1(input: &str) -> usize {
    let mut mainboard = Mainboard::parse(input);
    mainboard.repair_deducible();
    mainboard.print_time()
}

fn part2(input: &str) -> usize {
    let mut mainboard = Mainboard::parse(input);
    mainboard.repair_full();
    mainboard.print_time()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const TINY_EXAMPLE: &str = "\
F-7
|#|
L-J";

    const LARGE_EXAMPLE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_matches_tiny_example() {
        assert_eq!(part1(TINY_EXAMPLE), 50104);
    }

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 290521);
    }

    #[test]
    fn part1_matches_large_example() {
        assert_eq!(part1(LARGE_EXAMPLE), 1853455);
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), 662985);
    }

    #[test]
    fn part2_matches_large_example() {
        assert_eq!(part2(LARGE_EXAMPLE), 2663193);
    }
}
