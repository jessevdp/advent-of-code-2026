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

Fully repairing the mainboard.. I think loop detection is going to be my friend here. The description even states "single closed loop", but also incrementally: there's lots and lots of places where picking one tile over another would create a closed loop that's too short. Essentially rendering that `Edge` as `Blocked`.

But other than that, I have no idea where to start.

If we take this back down to the "single tile" level: there's lots of viable tiles. Lots and lots of "variations" of the grid that won't connect.

Simple brute force, where we just place one of the 6 tiles in every `Damaged` position then check for validity, is not going to work. Even if we can disregard permutations quite quickly on the first tile that doesn't connect.

I think we have to start from the first "normal" tile we find:

1. If properly connected, move there. (Back to 1.)
2. If not: figure out which tiles _could_ realistically be placed here (the `Tile::from_edges` logic from pt1 extended to also generate the _potentially possible_ tiles in a situation with more unknowns).
3. For each of those, back to 1.
4. If what we just placed closes the loop prematurely or hits a dead end, this path isn't the one.


For example, after our initial deductions the grid looks like:

```
F-7#F7
L.*...
F..JF.
L..7..
F.....
L-J#LJ
```

Starting from the top-left and heading right (`F`, `-`, `7`), the first damaged tile we reach is `*` at `(2, 1)`. Since the `7` above requires a connection from below, `*` _could_ fit `|`, `L`, or `J` (not `-`, `F`, or `7`).

If we place `J`, we move left to `(1, 1)`, where both `L` on the left and `J` on the right require a connection:

```
F-7#F7
L*J...
F..JF.
L..7..
F.....
L-J#LJ
```

We MUST place `-`, which connects to `L` and back up to `F`, closing a 6-tile loop too soon. We've hit a dead end after placing just 2 tiles.

There's no formula to pre-calculate how many branches a board has — it depends on the layout, so you can only find out by actually tracing them. Tracing all possible branches from `F-7` on this `6×6` mainboard (which has 17 damaged tiles left after `repair_deducible`) gives 1 valid solution and 12 dead-end branches (`...` stands for the initial `F-7`):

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

Compare walking those 13 possible branches to the naive brute force approach, where we try all combinations of 6 possible tiles for those 17 damaged tiles (`6^17` = ~17 trillion combinations).

I'm curious if we could potentially speed up the process by running `repair_deducible` after each guess? Would that actually be faster? It would/could place tiles in completely unconnected places. Potentially massively speeding things up?

Does that mean that after running `repair_deducible` I'd have to re-check if we're potentially done now? And maybe if any premature loops occurred elsewhere on the board (where tiles changed). Though: only checking our "golden path" might also be fine since a premature loop elsewhere still means our current path will eventually hit a dead end or premature loop.

What would it look like on our example grid? How many branches do we end up exploring? Is it worth trying out?

Suppose we place `|` at `(2, 1)` and run `repair_deducible`. That single guess cascades across the board and immediately fills in 12 more tiles, leaving just 4 damaged tiles in a `2×2` pocket:

```
F-7#F7
L7|FJ|
FJLJFJ
L..7L7
F..L7|
L-J#LJ
```

Because `(2, 1)` now blocks the right side of `(1, 1)`, `(1, 1)` is forced to be `7`, which forces `J` below it, and the entire right half of the board falls into place. From there, walking the circuit follows known tiles until `(2, 3)`, where only two choices remain (`-` or `F`), and either one deduces the final 3 tiles.

With `repair_deducible` running after every guess, the 13 branches on the `6×6` board drop to 4, at most 2 guesses deep:

| Guesses | Outcome | What happened |
|---|---|---|
| 1 (`J` at `(2, 1)`) | early loop (6/34) | `repair_deducible` fills 10 tiles; walk immediately closes `F-7 / L-J` |
| 1 (`L` at `(2, 1)`) | early loop (22/34) | `repair_deducible` fills 12 tiles, eliminating 9 dead-end branches at once |
| 2 (`\|` at `(2, 1)`, `-` at `(2, 3)`) | early loop (28/34) | `repair_deducible` fills the last 3 tiles; walk closes early |
| 2 (`\|` at `(2, 1)`, `F` at `(2, 3)`) | solution (34/34) | `repair_deducible` fills the last 3 tiles; walk visits every trace |

That's a big win even on a `6×6` board! Let's try this!
