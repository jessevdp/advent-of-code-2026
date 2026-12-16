#[path = "../src/bin/day10/main.rs"]
#[allow(dead_code, unused_imports)]
mod day10;

use divan::AllocProfiler;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench]
fn part1(bencher: divan::Bencher) {
    let input = aoc::input::read(10);
    bencher.bench(|| day10::part1(divan::black_box(&input)));
}

#[divan::bench(sample_count = 10, sample_size = 1)]
fn part2(bencher: divan::Bencher) {
    let input = aoc::input::read(10);
    bencher.bench(|| day10::part2(divan::black_box(&input)));
}
