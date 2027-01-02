# Day 10: Icy Expanse

## Part 1

What immediatly stands out to me is that the requirements state that "Two robots may not simultaneously occupy the same path or shelter." BUT the actual examples only ever show regions where each robot physically can only reach 1 shelter and their paths can't cross. (Without removing/harvesting crystals, that is; the crystals act as barriers and separate each robot into their own sub-region.)

The first example region:

```
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
```

Cut into its sub regions:

```
@#... @.... @....
.#.#. .###. .####
...#. .#.#. .#...
.#### .#.#. .#.#.
....S ...#S ...#S
```

Looking at my own input, it looks like it follow that same pattern! There are rectangular "sub" regions in each pattern each with a single `@` (robot) and `S` (shelter) in them.

Using that assumption, part 1 becomes simple pathfinding.

The input also isn't huge. I bet any old pathfinding algorithm will finish quickly enough.

### Cutting the Region into Sub-Regions

Each region is divided into sub-regions using a vertical column of only `#` (time crystal) tiles. If I extend my current `Grid` data structure so I'm able to loop over `grid.columns()` I can do something like:

```ruby
# ruby pseudo code
dividers = grid.columns.each_with_index
    .filter { |column, i| it.all? { |cell| cell.value == :crystal } }
    .map { |column, i| i }
```

### Over-engineering the Toolkit

I had a lot of fun building out `Grid::slice` (for cutting up subgrids) and a proper pathfinding module. Most of it isn't even needed here — honestly, even the subgrids aren't needed. Since the `#` columns already wall each robot off, I could have just run pathfinding straight on the full region from each `@` to any `S`.

Still, it was a good excuse to build some reusable pieces.

Once those were ready, I hacked together a quick solution for Part 1. Didn't even bother parsing the characters into a proper `Tile` enum or wrapping anything in a `Region` struct — hoping Part 2 gives a clearer idea of what data structure fits both parts cleanly.

## Part 2

In broadcast mode, every instruction goes to all robots in a region at once. My first instinct is to abuse our pathfinding module for this too, moving all robots simultaneously until every robot sits on its shelter.

Each robot is still walled off in its own sub-region, so the rule about overlapping doesn't come into play here either.

A node in the search graph is the list of all robot positions in the region. From any state, there are up to 4 successors — one for broadcasting up, down, left, or right — each costing `1` instruction. For each direction, every robot steps if the neighbor tile is open, or stays put if it hits `#` or the edge. If none of the robots moved, discard that successor.

The goal is every robot sitting on a shelter tile at the same time.

### Picking a Heuristic

At first I thought: multiple robots, so sum the costs and sum the distance estimates. That's wrong. One broadcast is still `1` instruction, and it can move several robots closer at the same time — so summing distances overestimates.

Using Manhattan distance as a heuristic is good enough for finding the shortest path from a single robot to a single shelter. Here — moving up to 12 robots into their shelters at once — it might not be good enough.

What if we first compute the actual distance from every tile to its shelter? We already built `pathfinding::reachable` during our Part 1 over-engineering. Each walkable tile only ever connects to one shelter, so running `reachable` from each shelter gives every tile its exact distance.

The longest distance from any robot to its shelter becomes the heuristic for the group. Hopefully that steers the search in the right direction.

### Cleaning Up Part 1 Too

Those precomputed distances also solve Part 1: just sum the distance for each robot's starting position. It might do slightly more work than single-target A\*, though on these maze-like grids that's probably negligible. That lets me drop the subgrids from Day 10 and replace the messy Part 1 code with a proper `Region` (a `Grid` of `Tile`s plus the robot positions) for both parts.

## Performance (Round 1)

### Mechanical Cleanups

That exact-distance heuristic worked on the first try. Out of curiosity I also tried plain Manhattan distance (each robot to its own shelter) to see how it compares:

| Region | Robots | Exact distance | Manhattan distance |
| --- | ---: | ---: | ---: |
| 1 | 4 | 6,580 states (16 ms) | 101,705 states (78 ms) |
| 2 | 12 | 21,962 states (60 ms) | 2,547,616 states (6.80 s) |
| 3 | 5 | 20,997 states (19 ms) | 953,050 states (1.58 s) |
| 4 | 3 | 40,933 states (22 ms) | 655,157 states (582 ms) |
| 5 | 2 | 139,391 states (62 ms) | 1,162,761 states (645 ms) |
| **Total** | | **229,863 states (179 ms)** | **5,420,289 states (9.68 s)** |

Precomputing the distances across all 5 regions took ~0.6ms total and made the search ~54× faster (over 100× faster on the 12-robot region). Definitely worth it.

Still, over 100 ms felt like a lot, so I set up [divan](https://github.com/nvzqz/divan) to benchmark properly. That put the warm median at **134.6 ms** — and revealed **1.8 million heap allocations (155 MB)** per run.

A few cleanups without sacrificing readability:

- Switching the precomputed distances from a `HashMap` to a `Grid` dropped Part 2 from **135 ms → 117 ms** (array lookup instead of hashing on every heuristic call).
- Returning a fixed `[Option<_>; 4]` array from the successors closure instead of collecting into a `Vec` cut **230k allocations (29 MB)**, though wall time barely moved.
- Avoiding cloning every visited node inside `pathfinding::search` cut another **327k allocations (36 MB)** and let `search` drop its `Clone` bound, though wall time barely moved here either.
- Swapping Rust's default SipHash `HashMap` in `pathfinding::search` for `rustc-hash` (`FxHashMap`) was the biggest win: **111 ms → 72 ms** on Part 2 and **380 µs → 184 µs** on Part 1 (roughly 2× faster than where we started).

| Step | Part 1 | Part 1 allocs | Part 2 | Part 2 allocs |
| --- | ---: | ---: | ---: | ---: |
| Baseline | 390.3 µs | 3,388 (743.7 KB) | 134.6 ms | 1,806,720 (154.6 MB) |
| `Grid<Option<usize>>` distances | 350.8 µs | 3,353 (583.3 KB) | 116.9 ms | 1,806,685 (154.4 MB) |
| `[Option<_>; 4]` successors | 328.1 µs | 3,353 (583.3 KB) | 126.1 ms | 1,576,822 (125.0 MB) |
| `PathKey` (no node clones) | 379.6 µs | 3,353 (491.0 KB) | 111.1 ms | 1,249,856 (88.5 MB) |
| `rustc-hash` (`FxHashMap`) | 184.0 µs | 3,353 (491.0 KB) | 71.6 ms | 1,249,856 (88.5 MB) |

### A Tighter Heuristic

Everything above was mechanical: fewer allocations, a faster hash, direct array lookups. The search itself still expanded the same 229,863 states.

To actually cut the number of states, we need a tighter heuristic — one that still never overestimates. If we only look at each robot's distance to its shelter, `max(distance)` is already as tight as you can get: if every robot's path happened to line up on the exact same instructions, `max(distance)` would be the exact answer.

But different directions can never happen on the same broadcast. Take two tiny pockets side by side:

```
######    ###
#@..S#    #@#
######    #.#
          #.#
          #S#
          ###
```

- **Robot 1** needs `R R R` (3 steps).
- **Robot 2** needs `D D D` (3 steps).

Comparing the three heuristics on that starting state:

- **Manhattan distance:** `max(3, 3) = 3`
- **Exact maze distance:** `max(3, 3) = 3`
- **Per-direction max:** `max(R) + max(D) = 3 + 3 = 6` (the exact answer)

More generally, if every robot must use at least some number of `up`, `down`, `left`, and `right` instructions to reach its shelter, then any valid solution must send at least `max(up) + max(down) + max(left) + max(right)` broadcasts.

One catch: you can't just count the instructions along *one* shortest path. If a pocket has a loop, a robot might have a route around the top that uses `2` ups and another route around the bottom that uses `0` ups — taking the counts from the first path could overestimate. Instead, we want the minimum number of each instruction across *any* path to the shelter. Turns out none of the pockets in my input even have loops, so it wouldn't have mattered here — still nice to compute the true minimum per direction so it stays valid even if they did.

| Heuristic | States | Part 2 | Part 2 allocs |
| --- | ---: | ---: | ---: |
| `max(distance)` | 229,863 | 71.6 ms | 1,249,856 (88.5 MB) |
| `max(U) + max(D) + max(L) + max(R)` | 174,896 | 51.0 ms | 949,495 (63.6 MB) |

That replaces `distances_to_shelters`, so I rebuilt Part 1 to just call `pathfinding::shortest_path` directly per robot (162.7 µs, 2,879 allocations / 302.2 KB).

## Performance (Round 2)

### Making Pathfinding Cheaper per State

There are two ways to speed up a graph search: visit fewer states (a tighter heuristic), or spend less work per state. After the per-direction heuristic, part 2 still takes ~52 ms and makes almost a million allocations, mostly because our pathfinding module does more work than it needs to.

#### Dropping Per-Node `Rc` Allocations

Our original pathfinding module felt really clean: `reachable` and `shortest_path` both reused the exact same `search()` iterator.

Inside `search()`, each step in a `Path` lived in its own `Rc` pointing to its parent step. That works well for `reachable`: because it yields a `Path` on every step, wrapping each step in an `Rc` lets it hand out paths without copying the whole route or requiring `Clone` on nodes.

For `shortest_path`, though, we only ever return one path at the end. Running it through `search()` still meant a separate `Rc` heap allocation for every single node the search discovered — hundreds of thousands of tiny allocations thrown away the moment we find the goal.

To avoid that, I built a custom `IndexMap` inspired by the [`indexmap`](https://crates.io/crates/indexmap) crate (with AI coaching me through writing an open-addressing hash table from scratch — can't take credit for the design, though I'm learning a lot). Each discovered node now lives once in a flat `Vec`, so the priority queue and parent links only pass around cheap `usize` indices, and we only follow those parent links to build a `Path` once we reach the goal.

Turns out those `Rc` allocations weren't the main bottleneck on wall time — part 2 only got 3% faster. Still, dropping ~235k allocations and 3 MB of peak memory is a nice cleanup:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 52.1 ms | 50.5 ms | -3.1% |
| States | 174,896 | 174,896 | — |
| Peak live | 18.9 MB | 15.8 MB | -16.4% |
| Total churned | 64.5 MB | 62.0 MB | -3.9% |
| Allocs | 949,495 | 713,705 | -24.8% |
| Grows | 222 | 312 | +40.5% |

#### Skipping `Path` Reconstruction

Even better: Day 10 never actually uses the `Path` — both parts only ever ask for the cost.

So I added cost-only variants to `aoc::pathfinding`: `.shortest_cost()` and `.reachable_costs()`, which just return each reached node and its cost without building a `Path` at all.

On part 1, skipping path reconstruction across all 26 robot searches cut allocations by 87% and dropped runtime by nearly a third:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 91.0 µs | 63.0 µs | -30.8% |
| Peak live | 126.8 KB | 122.7 KB | -3.2% |
| Total churned | 469.9 KB | 395.6 KB | -15.8% |
| Allocs | 1,328 | 176 | -86.7% |
| Grows | 241 | 170 | -29.5% |

On part 2, the main search already only built one path at the end, so the gain is mostly from precomputing `min_direction_counts_to_shelters` with `reachable_costs` (~13k fewer allocations):

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 50.5 ms | 48.2 ms | -4.6% |
| States | 174,896 | 174,896 | — |
| Peak live | 15.8 MB | 15.8 MB | — |
| Total churned | 62.0 MB | 61.6 MB | -0.6% |
| Allocs | 713,705 | 700,333 | -1.9% |
| Grows | 312 | 288 | -7.7% |

#### Unweighted Searches

In both parts of Day 10, every move costs 1 — yet we were still pushing states through a `BinaryHeap` built for graphs where edges have different weights.

When every step has the same cost, we can drop the heap altogether:

- **Without a heuristic (part 1):** a plain `VecDeque` (classic BFS) is enough. Because every step adds 1, states are discovered in exact distance order, so there's nothing to sort.
- **With a heuristic (part 2):** a state's priority (`cost + heuristic`) is always a small whole number — at most a few hundred here. Instead of a `BinaryHeap` shuffling elements around on every push and pop, we can keep a list of buckets (`Vec<Vec<...>>`), one bucket per priority. Pushing just appends to `buckets[priority]`, and popping just takes from the lowest non-empty bucket.

On part 1, switching to `VecDeque` BFS cut another 17%:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 63.0 µs | 52.3 µs | -17.0% |
| Peak live | 122.7 KB | 122.6 KB | -0.1% |
| Total churned | 395.6 KB | 393.9 KB | -0.4% |
| Allocs | 176 | 176 | — |
| Grows | 170 | 171 | +0.6% |

On part 2, switching to the bucket queue cut runtime by 22%. Memory and allocations ticked up slightly because the bucket queue visits tied priorities in a different order and expands ~4.7k more states:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 48.2 ms | 37.4 ms | -22.4% |
| States | 174,896 | 179,596 | +2.7% |
| Peak live | 15.8 MB | 17.3 MB | +9.7% |
| Total churned | 61.6 MB | 68.6 MB | +11.3% |
| Allocs | 700,333 | 719,247 | +2.7% |
| Grows | 288 | 1,085 | +276.7% |

#### Polishing `aoc::pathfinding`

I didn't need all of these variations just for Day 10, but I wanted to keep a nice generic pathfinding module in `aoc` — and it was fun polishing up a fast version of every combination instead of hacking together only the two Day 10 uses.

```rust
// Unweighted BFS (cost only)
unweighted(start, |p| neighbors(p)).shortest_cost(|p| is_goal(p));

// Unweighted A* (bucket queue)
unweighted(start, |p| neighbors(p))
    .heuristic(|p| estimate(p))
    .shortest_path(|p| is_goal(p));

// Weighted Dijkstra flood-fill (cost only)
weighted(start, |p| weighted_neighbors(p)).reachable_costs();
```

```text
weighted(start, next)
 └─ Weighted
     ├─ .heuristic(h) ─► WeightedWithHeuristic
     │    ├─ .shortest_cost(goal) ──┐
     │    └─ .shortest_path(goal) ──┤
     ├─ .shortest_cost(goal) ───────┼─► astar::find_goal
     ├─ .shortest_path(goal) ───────┘
     ├─ .reachable()         ─────────► astar::iter_paths
     └─ .reachable_costs()   ─────────► astar::iter_costs

unweighted(start, next)
 └─ Unweighted
     ├─ .heuristic(h) ─► UnweightedWithHeuristic
     │    ├─ .shortest_cost(goal) ──┐
     │    └─ .shortest_path(goal) ──┴─► astar::find_goal
     ├─ .shortest_cost(goal) ───────┐
     ├─ .shortest_path(goal) ───────┴─► bfs::find_goal
     ├─ .reachable()         ─────────► bfs::iter_paths
     └─ .reachable_costs()   ─────────► bfs::iter_costs
```

### Fixed-Size Stack Fleets

Even after reworking `aoc::pathfinding`, part 2 is still making over 700,000 heap allocations. Every state in the search is a `Vec<Point>`, so every single broadcast allocates a fresh `Vec` on the heap (4 per expanded state, ~718k in total).

The number of robots in a region is known upfront and never changes during the search (up to 12 in my input). Since it's fixed, we don't need a heap-allocated `Vec` — we can keep the positions in a stack array like `[Point; 12]`.

Even better, we don't have to pay for 12 slots on regions with fewer robots (the 2-robot region accounts for most of the search). Using Rust's `const` generics (`FixedFleet<const N: usize>`), we can pick the exact array size for each region once before starting (and a tiny `macro_rules!` macro generates the `1..=12` dispatch arms instead of writing them out by hand).

Purely as an exercise, I kept the `Vec<Point>` version around (`DynamicFleet`) behind a `Fleet` trait, so we fall back to it if a region ever has more than 12 robots.

Moving off `Vec` wiped out 99.9% of allocations and cut runtime by nearly a third (the remaining 858 allocations and 1,085 grows are just parsing, precomputation, and the pathfinding data structures growing):

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 37.4 ms | 26.6 ms | -29.0% |
| States | 179,596 | 179,596 | — |
| Peak live | 17.3 MB | 15.5 MB | -10.6% |
| Total churned | 68.6 MB | 43.8 MB | -36.1% |
| Allocs | 719,247 | 858 | -99.9% |
| Grows | 1,085 | 1,085 | — |

### Packing Coordinates into `u8`

With heap allocations out of the way, each robot position is still a `Point` (`isize` × 2 = 16 bytes) — so a 12-robot state is 192 bytes. On every broadcast direction from a state, we copy the current positions to compute the next state, hash it in `IndexMap` (inside `SearchTree`) to check if we've seen it before, and store it in `SearchTree`'s flat `Vec` if it's new.

The grid size is known upfront, and the largest region in my input is 97×49 — well under 256×256. That means coordinates fit in a `u8`, so a `CompactPoint { x: u8, y: u8 }` shrinks each robot from 16 bytes down to 2 bytes (4 bytes total for a 2-robot region, 24 bytes for a 12-robot one).

Just like the `DynamicFleet` fallback, keeping `Point` around for grids larger than 256×256 is complete overkill for this puzzle — purely an exercise to see if we can have our cake and eat it too: get the compact optimization while still falling back cleanly when either assumption doesn't hold. Making both `FixedFleet<P, N>` and `DynamicFleet<P>` generic over any point type (`Into<Point> + TryFrom<Point>`) keeps the grid-size check independent from the robot-count check.

Smaller states mean less memory in `SearchTree`, faster hashing in `IndexMap`, and fewer cache misses:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 26.6 ms | 22.7 ms | -14.5% |
| States | 179,596 | 179,596 | — |
| Peak live | 15.5 MB | 12.3 MB | -20.4% |
| Total churned | 43.8 MB | 29.5 MB | -32.6% |
| Allocs | 858 | 858 | — |
| Grows | 1,085 | 1,085 | — |

### Solving Regions in Parallel

All 5 regions in part 2 are independent — each runs its own search and we just multiply the results at the end. By running the searches in parallel we can get the total runtime down to roughly that of the slowest region:

| Region | Robots | States | Share of runtime |
| --- | ---: | ---: | ---: |
| 1 | 4 | 5,771 | ~6% |
| 2 | 12 | 12,656 | ~23% |
| 3 | 5 | 9,206 | ~7% |
| 4 | 3 | 27,743 | ~15% |
| 5 | 2 | 124,220 | ~49% |

Running each region on its own thread with `std::thread::scope` drops the runtime right to region 5's share:

| Metric | Before | After | Change |
| --- | ---: | ---: | ---: |
| Median | 22.7 ms | 12.9 ms | -43.0% |
| States | 179,596 | 179,596 | — |
| Peak live | 12.3 MB | 12.3 MB | — |
| Total churned | 29.5 MB | 29.5 MB | — |
| Allocs | 858 | 875 | +2.0% |
| Grows | 1,085 | 1,085 | — |

One nice surprise: I expected peak live memory to grow with all 5 search trees alive at once, but it didn't budge. The 4 smaller regions finish and drop their trees well before region 5 hits its own peak, so we get the speedup without paying extra peak memory.

