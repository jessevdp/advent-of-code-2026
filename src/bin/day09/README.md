# Day 9: Peaceful Parlor

## Part 1

### Repairing the mainboard

Right off the bat this looks like the sort of puzzle where that needs to be solved incrementally. Any change to the mainboard gives more information; based on which it might be possible to make more changes. We keep going until we've not been able to make _any_ changes for a full round.

I already have a pretty solid Grid data structure that will come in quite handy!

I think most of the puzzle revolves around one central question: does the neighboring tile want a connection? Or more specifically? Which two neighboring tiles want to be connected? If we have two neighboring tiles that both have an open end pointing at us -> we can swap in the right tile.

From the examples:

```
F*7#..
......
F...F.
L..7..
......
...#..
```

Looking at the neighbors of `*` here:

```
F*7
 .
```

```
up: –
down: ?
left: true
right: true
```

`left + right` means we need to put in a horizontal (-) connector.

The example also shows us that around grid edges and around obstructions it is possible to deduce even when the other tiles are still unknown. The top-left edge has only 2 possible outlets and if they're both unknown... its safe to assume we need an `F` shaped tile. So my "one central question" from earlier was a bit too simplistic.

In any case... we need some function that given some information about the surroundings of any (damaged/unknown) tile, tells us what that tile can be.

Pattern matching seems like the right tool for the job?


A very simplistic example:

```rust
enum Edge {
    Required,
    Blocked,
    Unknown,
}

use Edge::*;

let above = Blocked;
let below = Unknown;
let left = Required;
let right = Required;

match (above, below, left, right) {
    (_, _, Required, Required) => Some(Tile::Horizontal), // <- match!
    (Blocked, Blocked, _, _) => Some(Tile::Horizontal),
    // ...
    _ => None,
}
```

Any situtation where we have 2 edges that are either `Required` or `Blocked` -> we can place a `Tile`!

---

Now we have to figure out the edges.

I think pattern matching is our friend here too. Each `Tile` has 4 `Sides`:

```rust
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

let tile = grid.get(cell.point + Vector::UP);
let side = Side::Bottom;

match (tile, side) {
    (Some(Tile::Vertical), Side::Bottom) => Edge::Required, // <- match!
    // ...
    (None, _) => Edge::Blocked,
    (Some(Tile::Obstruction), _) => Edge::Blocked,
    // ...
}
```

Alternatively we can model it as a part of `Tile` -> `Tile::edge`. Then deal with "out of bounds" (`None`, in the pattern matching above) separately.

```rust
let above = grid
    .get(point + Vector::UP)
    .map_or(Edge::Blocked, |cell| cell.value.edge(Side::Bottom));
```

I feel like I have all the tools I need to take a crack at this portion. Let's just get to it.

#### Walking the grid vs. (local) recursion

If we change a Tile that has impact on that tile's direct neighbors. Those _might_ become knowable. Initially I mentioned probably just scanning the grid top-to-bottom, left-to-right over and over considering each unknown tile each time. But in a situation where we're only solving a couple of unknowns in the top-left corner of the grid waiting on iterations over all of the other unknown tiles in the grid might just be wasteful and slow.

Using recursion we can "reconsider" any unknown neighbors just after updating self. That potentially helps more efficiently solving the whole thing. It might even solve the whole thing after just 1 iteration? As it would keep recursing through its neighbors until there's nothing left to change?

Though I'm unsure if that could stack overflow? And maybe we don't need this potential speed improvement?

If I have time / or I think I need it -- I definetly want to experiment with this vs scanning the grid.

Instead of recursion I could also:
1. make a single pass
2. put all `unknown` neighbors of changed tiles into a queue to be re-examined
3. if re-examining changes anything -> put its neighbors on the queue (back to 2!)

That initial "make a single pass" could just be us putting all the unknown tiles (`Tile::Damaged`) onto the queue so they'll be picked up naturally.

I might actually just start there. Instead of sequential passes.

### Calculating reprinting time

This part is straightforward. Each trace has a fixed base print time (and obstructions or still-damaged tiles contribute `0`), multiplied by a position factor of `1 + y + (x * 1000)`. Summing that across every cell in the grid gives the total print time.

## Part 2

Fully repairing the mainboard.. I think loop detection is going to be my friend here. The description even states "single closed loop", and that also helps incrementally: there's lots of places where picking one tile over another would create a closed loop that's too short. Essentially rendering that `Edge` as `Blocked`.

### Naive brute force

Even after Part 1's local deduction fills in everything it can, trying all 6 trace shapes in every remaining damaged cell isn't going to work:

| Board | Damaged left after Part 1 | `6^n` combinations |
|---|---|---|
| `6×6` example | 17 | `1.7 × 10^13` (~17 trillion) |
| `10×10` example | 32 | `8.0 × 10^24` |
| `140×140` input | 2,102 | `4.7 × 10^1,635` |

Even the tiny `6×6` example leaves 17 trillion combinations. We need something smarter than trying every permutation.

### Walking and branching

Instead of guessing across the whole board at once, I can start from the first known trace tile and walk the loop step by step:

1. Compute the target loop length (`width * height - obstructions`).
2. Start at a known trace tile and walk along one of its connected sides.
3. If the next tile is already known and connects back to us, keep walking.
4. Whenever we hit a damaged tile along the path, there are several possible tiles that could fit here based on its known edges. We list all of them, spawn a branch for each possible future, and keep walking each one until it either finishes the full loop, hits a dead end, or closes a loop too early.

For example, after Part 1's deductions the `6×6` grid looks like:

```
F-7#F7
L.*...
F..JF.
L..7..
F.....
L-J#LJ
```

Starting from the top-left and heading right (`F`, `-`, `7`), the first damaged tile we reach is `*` at `(2, 1)`. Since the `7` above requires a connection from below, `*` could fit `|`, `L`, or `J` (not `-`, `F`, or `7`).

If we place `J`, we move left to `(1, 1)`, where both `L` on the left and `J` on the right require a connection:

```
F-7#F7
L*J...
F..JF.
L..7..
F.....
L-J#LJ
```

We must place `-`, which connects to `L` and back up to `F`, closing a 6-tile loop too soon. We've hit a dead end after placing just 2 tiles.

Tracing all possible branches from `F-7` on this `6×6` board gives 1 valid solution and 12 dead-end branches (`...` stands for the initial `F-7`):

| Placed tiles | Outcome | Path |
|---|---|---|
| 2 | early loop (6/34) | `...J-L` |
| 8 | dead end (no valid tile) | `...L7J--FL--7JFJ-LF` |
| 8 | dead end (no valid tile) | `...L7J--FL7JFL-JFJ7` |
| 9 | dead end (no valid tile) | `...\|LJFJF7\|JF\|\|LJ\|` |
| 9 | dead end (no valid tile) | `...L7JFL7L7LJ\|\|7F` |
| 10 | early loop (22/34) | `...L7JFL7JFJ-LFJ7LFJ7L` |
| 11 | dead end (no valid tile) | `...L7J--FL--7L7LJ\|\|7F` |
| 11 | dead end (no valid tile) | `...L7JFL7L7LJ\|7LFJ\|7F` |
| 13 | dead end (no valid tile) | `...L7J--FL--7L7LJ\|7LFJ\|7F` |
| 13 | dead end (no valid tile) | `...L7J--FL7JFL-J\|F7L7LJ\|\|7F` |
| 15 | early loop (28/34) | `...\|LJFJF7\|JFL7\|JL7L7--LFJ7L` |
| 15 | dead end (no valid tile) | `...L7J--FL7JFL-J\|F7L7LJ\|7LFJ\|7F` |
| 17 | solution | `...\|LJFJF7\|JFL7\|JL7L7F\|J-LFJ7LFJ7L` |

We can speed this up by running `repair_deducible` after each guess. Placing `|` at `(2, 1)` and deducing immediately cascades across the board and fills in 12 more tiles, leaving just 4 damaged tiles in a `2×2` pocket:

```
F-7#F7
L7|FJ|
FJLJFJ
L..7L7
F..L7|
L-J#LJ
```

With `repair_deducible` running after every guess, the 13 branches on the `6×6` board drop to 4, at most 2 guesses deep:

| Guesses | Outcome | What happened |
|---|---|---|
| 1 (`J` at `(2, 1)`) | early loop (6/34) | `repair_deducible` fills 10 tiles; walk immediately closes `F-7 / L-J` |
| 1 (`L` at `(2, 1)`) | early loop (22/34) | `repair_deducible` fills 12 tiles, eliminating 9 dead-end branches at once |
| 2 (`\|` at `(2, 1)`, `-` at `(2, 3)`) | early loop (28/34) | `repair_deducible` fills the last 3 tiles; walk closes early |
| 2 (`\|` at `(2, 1)`, `F` at `(2, 3)`) | solution (34/34) | `repair_deducible` fills the last 3 tiles; walk visits every trace |

That's a big win on the `6×6` board, and it also solves the `10×10` example. On the real `140×140` input though, it's way too slow and runs out of memory.

#### Extra rules on top of Part 1

Whenever we place a tile — either a guess or something deduced after a guess — we can reject a branch right away if it breaks either of two rules:

- It makes a neighboring tile impossible (0 possible shapes left, which also covers dead ends).
- It closes a premature loop shorter than the full circuit.

#### Why branching is too slow

Even with those extra rules, branching still blows up on the real `140×140` input.

Walking from `(0, 0)`, the first 14 damaged tiles we hit along the path all have only 1 surviving option. Then at step 459, we hit a `2×2` pocket at `(31, 10)`:

```
Before      Option |    Option 7
-J..FJ      -J||FJ      -JLJFJ
--..|#      --J||#      ---7|#
---J|F      ---J|F      ---J|F
```

**Both** `|` and `7` survive. Neither makes any neighbor impossible, neither hits a dead end, and neither closes an early loop. We just don't have enough information in this part of the board yet to know which one is right.

So the walker keeps both futures alive and keeps walking. Following one of them, it doesn't hit a contradiction until step ~2,750 — after passing **15 more** 2-way branch points along the way. That's `2^15` (over 32,000) combinations of unrelated pockets explored before it can even unwind a single wrong guess, and we're only ~14% of the way around the board. Keeping all those possible futures alive multiplies out of control.

### Skipping what we don't know yet

What separates the new approach from branching is simple: we don't need to guess at all.

When a spot on the board still has 2 or more possible futures, we just don't have enough information to be working on that part of the mainboard right now. Instead of keeping those futures around and branching over them, we skip that spot and move on, because other places on the grid _are_ solvable right now.

We use the exact same checks we already had: for each damaged tile, we test each possible shape on a cloned board, run local deduction from its damaged neighbors (rejecting the future if any neighbor ends up with 0 possible shapes), and walk from every changed tile to reject any premature loop. If **only 1** possible future survives, we know that tile (and everything it deduced) must be right, so we keep that board. If 2 or more survive, we throw the clones away and leave that spot alone for now.

Here's a real `4×4` pocket from the `140×140` input where Part 1 gets stuck:

```
F7#F
|..J
L..F
#FJ|
```

Every `.` has two unknown neighbors, so Part 1 can't touch it. Testing the possible tiles at `(1, 1)` and deducing gives 2 ways to fill the pocket:

```
Option 1    Option 2
F7#F        F7#F
|L-J        ||FJ
L-7F        LJ|F
#FJ|        #FJ|
```

Option 2 closes a 6-tile loop (`F7 / || / LJ`) right away, so it's out. Only Option 1 survives, and the whole pocket gets solved without guessing.

We keep doing passes over the board for as long as we have enough information to solve little bits in different areas. Each pass feeds new information to neighboring pockets until the whole board comes together. On the `140×140` input, it finishes in just 3 passes:

| Pass | Damaged tiles left |
|---|---|
| After Part 1 | 2,102 |
| Pass 1 | 104 |
| Pass 2 | 10 |
| Pass 3 | 0 |

If a pass ever finished with damaged tiles still left, _that_ would be the point where we'd have to branch over multiple possible futures. For this input we never even hit that.

#### Performance note

I wondered if walking a path from scratch on every changed tile (`O(N)` in the worst case) would be too slow, and thought about caching and merging path segments as tiles get placed. Turns out it wasn't needed — the uncached version solves the `140×140` input in ~33ms.

### Optimizing

After comparing notes with someone else's solution, I got curious where the time actually goes (on the full `140×140` input). I figured cloning the whole grid on every guess would be the main culprit.

Turns out it wasn't. Cloning the tile grid barely showed up at all — almost all the time was spent in `Path::walk`, re-walking the same traces over and over for more than a million steps total. Even after stripping out the `Vec` of points from `Path::walk` so it only counted steps, walking still took up most of Part 2.

#### Caching path endpoints

That brought back the idea I skipped in the note above: keeping track of path segments as tiles get placed instead of walking from scratch.

We add a second grid next to `tiles` where each open end of a path stores its other endpoint and how long the path is. Whenever we place a tile, we only look at the two neighbors it connects to:

- No connected neighbors yet -> new 1-tile path pointing to itself.
- One connected neighbor -> extend that path by 1 and update both ends.
- Two connected neighbors -> either merge two separate paths into one longer path, or — if they're already the two ends of the _same_ path — we just closed a loop, and we immediately know its length.

No more walking at all, and Part 2 dropped to ~3.7ms.

#### Replacing clones with an undo log

Adding that second grid did create a new problem: now cloning the board on every guess was copying a lot more memory (~126 MB total across ~1,300 guesses). Cloning finally _was_ the bottleneck.

Since a single guess only touches a handful of tiles and endpoints anyway, we can test guesses directly on the board and roll them back afterward. Before testing a guess, we turn on a small undo log that records the previous value of every tile or endpoint we overwrite. Once we know whether the guess is valid, we pop those entries back into place. If only one guess survives, we place it for real.

That cut Part 2 down to under **2ms** (~4× faster than where we started) and ~2.6 MB allocated total:

| Stage | Part 2 (warm) | Allocated |
|---|---:|---:|
| Original (`Path::walk` + cloning) | 7.84 ms | 86.5 MB |
| Caching path endpoints | 3.68 ms | 126.4 MB |
| Undo log (no cloning) | 1.73 ms | 2.57 MB |
