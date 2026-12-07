mod locations;
mod map;

use aoc::runner;

fn main() {
    runner::run(7, part1, part2);
}

fn part1(_input: &str) -> String {
    todo!()
}

fn part2(_input: &str) -> String {
    todo!()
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
