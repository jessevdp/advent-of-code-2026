use std::ops::Range;

use aoc::runner;

fn main() {
    runner::run(8, part1, part2);
}

fn part1(input: &str) -> String {
    let lines: Vec<_> = input.lines().collect();
    let raw_seed = lines[0].strip_prefix("Seed: ").unwrap().to_string();
    let start = lines[1]
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let length = lines[2]
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let end = start + length;

    let seed = Seed { initial: raw_seed };
    seed.read(start..end)
}

fn part2(input: &str) -> String {
    let lines: Vec<_> = input.lines().collect();
    let raw_seed = lines[0].strip_prefix("Seed: ").unwrap().to_string();
    let start = lines[1]
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1
        + 100000000000000;
    let length = lines[2]
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let end = start + length;

    let seed = Seed { initial: raw_seed };
    seed.read(start..end)
}

struct Seed {
    initial: String,
}

impl Seed {
    fn read(&self, range: Range<usize>) -> String {
        range.map(|i| self.char_at(i)).collect()
    }

    fn char_at(&self, i: usize) -> char {
        if i < self.initial.len() {
            self.initial.chars().nth(i).unwrap()
        } else {
            let n = self.step_for_index(i);
            let source_min = n - 1;
            let target_max = self.length_at_step(n) - 1;
            let i_offset = i - source_min;
            let source_i = target_max - i_offset;

            self.char_at(source_i)
        }
    }

    fn step_for_index(&self, i: usize) -> usize {
        if i < self.initial.len() {
            0
        } else {
            triangular_root_ceil(i + 1 - self.initial.len())
        }
    }

    fn length_at_step(&self, n: usize) -> usize {
        self.initial.len() + triangular_number(n)
    }
}

fn triangular_number(n: usize) -> usize {
    n * (n + 1) / 2
}

fn triangular_root_ceil(t: usize) -> usize {
    let n = ((8 * t + 1).isqrt() - 1) / 2;
    if triangular_number(n) < t { n + 1 } else { n }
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

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
