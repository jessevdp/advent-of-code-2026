use aoc::runner;

fn main() {
    runner::run(6, part1, part2);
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

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }
}
