use divan::AllocProfiler;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

macro_rules! bench_day {
    ($mod:ident, $day:literal) => {
        mod $mod {
            use aoc::solutions::$mod;

            #[divan::bench(sample_count = 100, sample_size = 1)]
            fn part1(bencher: divan::Bencher) {
                let input = aoc::input::read($day);
                bencher.bench(|| $mod::part1(divan::black_box(&input)));
            }

            #[divan::bench(sample_count = 100, sample_size = 1)]
            fn part2(bencher: divan::Bencher) {
                let input = aoc::input::read($day);
                bencher.bench(|| $mod::part2(divan::black_box(&input)));
            }
        }
    };
    ($mod:ident, $day:literal, part1_only) => {
        mod $mod {
            use aoc::solutions::$mod;

            #[divan::bench(sample_count = 100, sample_size = 1)]
            fn part1(bencher: divan::Bencher) {
                let input = aoc::input::read($day);
                bencher.bench(|| $mod::part1(divan::black_box(&input)));
            }
        }
    };
}

bench_day!(day01, 1);
bench_day!(day02, 2);
bench_day!(day03, 3);
bench_day!(day04, 4);
bench_day!(day05, 5);
bench_day!(day06, 6);
bench_day!(day07, 7, part1_only);
bench_day!(day08, 8);
bench_day!(day09, 9);
bench_day!(day10, 10);
bench_day!(day11, 11);
