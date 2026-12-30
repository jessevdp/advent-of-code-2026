#[path = "../src/bin/day11/condition.rs"]
#[allow(dead_code, unused_imports)]
mod condition;
#[path = "../src/bin/day11/instruction.rs"]
#[allow(dead_code, unused_imports)]
mod instruction;
#[path = "../src/bin/day11/operation.rs"]
#[allow(dead_code, unused_imports)]
mod operation;
#[path = "../src/bin/day11/program.rs"]
#[allow(dead_code, unused_imports)]
mod program;
#[path = "../src/bin/day11/span.rs"]
#[allow(dead_code, unused_imports)]
mod span;
#[path = "../src/bin/day11/span_set.rs"]
#[allow(dead_code, unused_imports)]
mod span_set;

use divan::AllocProfiler;
use program::Program;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench]
fn part1(bencher: divan::Bencher) {
    let input = aoc::input::read(11);
    bencher.bench(|| Program::parse(divan::black_box(&input)).run(2026));
}

#[divan::bench(sample_count = 500, sample_size = 1)]
fn part2(bencher: divan::Bencher) {
    let input = aoc::input::read(11);
    bencher.bench(|| {
        Program::parse(divan::black_box(&input))
            .inputs_for(2026)
            .len()
    });
}
