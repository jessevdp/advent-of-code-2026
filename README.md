# Advent of Code 2026

Solutions in Rust, learning the language as I go.

| Puzzle | Part 1 | Part 2 | P1 time | P1 peak / churn (allocs) | P2 time | P2 peak / churn (allocs) |
| --- | :---: | :---: | ---: | ---: | ---: | ---: |
| [Day 1: Dusty Shed](src/solutions/day01) | 🟢 | 🟢 | 72.4 µs | 42.5 KB / 67.2 KB (12) | 59.4 µs | 42.5 KB / 67.2 KB (12) |
| [Day 2: Fulminating Farmland](src/solutions/day02) | 🟢 | 🟢 | 2.66 µs | 964 B / 964 B (1) | 3.74 µs | 964 B / 964 B (1) |
| [Day 3: Foggy Forest](src/solutions/day03) | 🟢 | 🟢 | 116 µs | 36.9 KB / 36.9 KB (2) | 3.29 ms | 36.9 KB / 36.9 KB (2) |
| [Day 4: Perilous Pier](src/solutions/day04) | 🟢 | 🟢 | 121 µs | 8 B / 32.2 KB (4,022) | 51.2 µs | 52.8 KB / 52.8 KB (2) |
| [Day 5: Rhythmic Factory](src/solutions/day05) | 🟢 | 🟢 | 8.26 µs | 3.83 KB / 5.50 KB (351) | 1.97 ms | 254 KB / 760 KB (122,676) |
| [Day 6: Obscured Airfield](src/solutions/day06) | 🟢 | 🟢 | 241 µs | 149 KB / 217 KB (1,695) | 261 µs | 410 KB / 479 KB (1,712) |
| [Day 7: Lava Flows](src/solutions/day07) | 🟢 | | 461 µs | 511 KB / 1.70 MB (11,803) | | |
| [Day 8: Word Pass](src/solutions/day08) | 🟢 | 🟡 | 240 ns | 88 B / 88 B (3) | 740 ns | 88 B / 88 B (3) |
| [Day 9: Peaceful Parlor](src/solutions/day09) | 🟢 | 🟢 | 918 µs | 1.48 MB / 1.52 MB (6) | 1.48 ms | 1.48 MB / 1.88 MB (3,720) |
| [Day 10: Icy Expanse](src/solutions/day10) | 🟢 | 🟢 | 52.3 µs | 123 KB / 394 KB (176) | 22.7 ms | 12.3 MB / 29.5 MB (858) |
| [Day 11: Sprawling Warehouse](src/solutions/day11) | 🟢 | 🟢 | 6.35 µs | 8.19 KB / 8.19 KB (1) | 853 µs | 4.21 MB / 11.2 MB (94) |
| Day 12: Unfathomable Workshop | | | | | | |
| **Total** | | | **2.00 ms** | | **30.67 ms** | **32.7 ms combined** |

### Legend

| Marker | Meaning |
| :---: | --- |
| 🟢 | Solved on my own |
| 🟡 | Solved on my own, looked up a math or algorithm detail |
| 🟠 | Took a hint on the approach, implemented it myself |
| 🔴 | Followed someone else's approach to learn from |

### Benchmarking

Each solution is benchmarked with [`divan`](https://github.com/nvzqz/divan) (`benches/time.rs`, median of 100 warm runs) and a custom cross-thread `GlobalAlloc` profiler (`benches/memory.rs`), excluding I/O (reading the input from disk and printing the answer). Memory shows peak live bytes, total bytes allocated (churn), and allocation count.

### AI Use

I used AI mainly to learn Rust from scratch and to dig deeper into how my solutions perform:

- **Learning Rust:** asking how to do things in Rust, untangling borrow-checker errors, and checking for more idiomatic ways to write code.
- **Exploring performance:** *after* solving a puzzle, sometimes asking "what did I leave on the table?" to learn more about memory layout and allocations — or having it spike and benchmark an optimization idea I had in mind so I could see if it was worth building.
- **Mechanical chores:** scaffolding unit tests, setting up benchmarks, and helping clean up my README notes.

I solve the puzzles themselves on my own. Whenever I took a hint or looked up a math or algorithm detail, the marker in the table above reflects that.

## Usage

```sh
cargo run -- 11         # run a single day
cargo run               # run all days
cargo test              # run all tests
cargo test day11        # run tests for one day
cargo clippy --all-targets
cargo bench                       # benchmark all days
cargo bench day11                 # benchmark one day
cargo bench --bench time day11    # timing only
cargo bench --bench memory day11  # memory only
```

Put puzzle inputs in `inputs/dayXX.txt` and puzzle descriptions in `puzzles/dayXX.md` (both gitignored).

Each day lives at `src/solutions/dayXX/` with its own notes in `README.md`. Shared helpers live in `src/lib.rs`.
