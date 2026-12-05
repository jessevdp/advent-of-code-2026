mod buttons;
mod screen;

use aoc::runner;

fn main() {
    runner::run(5, part1, part2);
}

fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }
}
