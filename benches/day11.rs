use aoc::solutions::day11;
use divan::AllocProfiler;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench]
fn part1(bencher: divan::Bencher) {
    let input = aoc::input::read(11);
    bencher.bench(|| day11::part1(divan::black_box(&input)));
}

#[divan::bench(sample_count = 500, sample_size = 1)]
fn part2(bencher: divan::Bencher) {
    let input = aoc::input::read(11);
    bencher.bench(|| day11::part2(divan::black_box(&input)));
}
