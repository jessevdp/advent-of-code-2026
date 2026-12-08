use aoc::runner;

fn main() {
    runner::run(8, part1, part2);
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
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }
}
