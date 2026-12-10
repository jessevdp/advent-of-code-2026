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


