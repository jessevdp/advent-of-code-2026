use std::env;

use aoc::runner;
use aoc::solutions::*;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        for day in 1..=11 {
            println!("=== Day {day} ===");
            run_day(day);
        }
    } else {
        for arg in args {
            let day: u8 = arg
                .parse()
                .unwrap_or_else(|_| panic!("invalid day number: {arg}"));
            run_day(day);
        }
    }
}

fn run_day(day: u8) {
    match day {
        1 => runner::run(1, day01::part1, day01::part2),
        2 => runner::run(2, day02::part1, day02::part2),
        3 => runner::run(3, day03::part1, day03::part2),
        4 => runner::run(4, day04::part1, day04::part2),
        5 => runner::run(5, day05::part1, day05::part2),
        6 => runner::run(6, day06::part1, day06::part2),
        7 => runner::run(7, day07::part1, |_| "(unsolved)"),
        8 => runner::run(8, day08::part1, day08::part2),
        9 => runner::run(9, day09::part1, day09::part2),
        10 => runner::run(10, day10::part1, day10::part2),
        11 => runner::run(11, day11::part1, day11::part2),
        _ => panic!("no solution for day {day}"),
    }
}
