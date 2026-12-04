use std::fmt::Display;
use std::time::Instant;

use crate::input;

pub fn run<R1: Display, R2: Display>(
    day: u8,
    part1: impl FnOnce(&str) -> R1,
    part2: impl FnOnce(&str) -> R2,
) {
    let input = input::read(day);

    run_part(1, &input, part1);
    run_part(2, &input, part2);
}

fn run_part<R: Display>(part: u8, input: &str, solve: impl FnOnce(&str) -> R) {
    let start = Instant::now();
    let result = solve(input);
    let elapsed = start.elapsed();

    println!("Part {part}: {result} ({elapsed:.2?})");
}
