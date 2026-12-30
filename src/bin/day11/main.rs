mod condition;
mod instruction;
mod operation;
mod program;
mod span;
mod span_set;

use aoc::runner;
use program::Program;

fn main() {
    runner::run(11, part1, part2);
}

fn part1(input: &str) -> i64 {
    Program::parse(input).run(2026)
}

fn part2(input: &str) -> usize {
    Program::parse(input).inputs_for(2026).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }

    #[test]
    fn inputs_for_matches_example_location_ids() {
        let inputs: Vec<_> = Program::parse(EXAMPLE).inputs_for(2026).values().collect();

        assert_eq!(
            inputs,
            vec![
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507,
            ]
        );
    }
}
