# Advent of Code 2026

Solutions in Rust.

## Usage

```sh
cargo run --bin day01
cargo test --bin day01
cargo clippy --all-targets
```

Put puzzle inputs in `inputs/dayXX.txt` and puzzle descriptions in `puzzles/dayXX.md` (both gitignored).

Each day lives at `src/bin/dayXX.rs`, or `src/bin/dayXX/main.rs` when split across multiple files. Shared helpers live in `src/lib.rs`.
