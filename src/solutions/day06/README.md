# Day 6: Obscured Airfield

## Part 1

Example input
```
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
```

Expanding all the relations gives:

```
1: 3 4 6
2: 5 9
3: 1 8
4: 1 9
5: 2 6 7
6: 1 5 8 9
7: 5 8
8: 3 6 7
9: 2 4 6
```

It seems that 6 is in the middle because in a 3x3 grid only the middle tile has 4 neighbours.

but that assumes:
- all neighbours need to be connected
- the grid must be square
- the grid is 3x3

If we assume all neighbours are always connected, we CAN however safely find the corners and edges of a grid of any size. And from there:

- fill in all the other tiles through direct relations
- find the grid size
- find the middle

> The lighting system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.

The description actually guarantees that the grid is square and all neighbours are connected. Good.

From the examples above:
```
# corners
2: 5 9
3: 1 8
4: 1 9
7: 5 8

# edges
1: 3 4 6
5: 2 6 7
8: 3 6 7
9: 2 4 6

# rest
6: 1 5 8 9
```

pick a corner:

```
2-5
|
9
```

finish each edge until we find another corner:

```
# corners
2: 5 9 <- gone!
3: 1 8
4: 1 9
7: 5 8

# edges
1: 3 4 6
5: 2 6 7 <- any edge or corner in here?
8: 3 6 7
9: 2 4 6

# rest
6: 1 5 8 9
```

From `5`, the only unplaced edge/corner neighbour is `7` (a corner) — top edge done.
From `9`, the only unplaced edge/corner neighbour is `4` (a corner) — left edge done.

```
2-5-7
|
9
|
4
```

Now we know the grid size (`3x3`) and have the top row and left column.

Fill the remaining tiles row by row: each tile `(r, c)` must be the unplaced neighbour shared by the tile above `(r - 1, c)` and the tile to the left `(r, c - 1)`:

- `(1, 1)`: shared by `5` and `9` -> `6`
- `(1, 2)`: shared by `7` and `6` -> `8`
- `(2, 1)`: shared by `6` and `4` -> `1`
- `(2, 2)`: shared by `8` and `1` -> `3`

```
2-5-7
| | |
9-6-8
| | |
4-1-3
```

The grid is rotated/flipped compared to the puzzle diagram, which doesn't change the middle: `(size / 2, size / 2)` = `(1, 1)` = `6`.

### Implementation thoughts

We need to expand the input into a lookup table (`Wiring`).

From there, there were two ways to go from the top and left edges to the middle:

- Build the (whole) grid incrementally.
- Write a recursive `resolve(point)` that walks back until it hits the top or left edge.

I ended up extending `Grid` with `set`, `filled`, and `map` and building the whole grid up front. Re-using `Grid`, `Point`, and `Vector` made the main loop really clean — no juggling parallel arrays and manual index math:

```rust
let top = grid[point + Vector::UP].value.unwrap();
let left = grid[point + Vector::LEFT].value.unwrap();
let top_left = grid[point + Vector::UP + Vector::LEFT].value.unwrap();
```

## Part 2

A square grid has 8 possible orientations (4 rotations, plus a horizontal flip with 4 rotations). To find the right one, we could generate all 8 grids and pick the one where the 3 reference lights line up:

- Add `rotate` / `flip` helpers to `Grid`.
- Build the grid from each of the 4 corners, with the two edges in either order (rotating and flipping at build time).

Alternatively, instead of rotating the whole grid, we only care about 4 points (`1`, `2`, `3`, and `2026`). Since the grid has a distinct center, we can compute a `Vector` from the center to each of those points, rotate/flip those vectors, and get their new coordinates:

1. Look up the grid coordinates of `1`, `2`, `3`, and `2026`.
2. Compute their `dx, dy` relative to the center.
3. Rotate/flip all 4 vectors the same way (8 orientations).
4. Check if `1`, `2`, and `3` line up with their target coordinates.
5. If they do, read the coordinate of `2026`; otherwise try the next orientation.

That's lightweight and reuses `Vector::rotate_90_cw` (plus a new flip method).

On the other hand, adding `rotate` / `flip` to `Grid` itself might be cleaner and reusable for future puzzles.

One catch from the example: the `3×3` grid doesn't sit at `(0, 0)` — light `1` is at `11,20`, `2` at `10,22`, and `3` at `12,20`, so the whole grid is shifted to `(10, 20)`. The prompt doesn't explicitly say the real grid is shifted too, only that lights `1`, `2`, and `3` go at `47,30`, `29,59`, and `56,35`. So we can't assume `(0, 0)` is the top-left corner — we need to handle an arbitrary offset, not just rotation and flipping.

That's OK though... We can translate between "world" and "grid" coordinates sort of easily. The "shape" that 1, 2, 3 must make together is known.

So let's say we get the "grid" location of 1, compare that with its "world" location. We can apply the same (inverse) offset to the other locations. Then check if they match up with 2, 3. And if so: resolve 2026.

We can also use the relative shape of 1,2,3 to find where 2, 3 _should_ be relative to 1. If we calculate `vector_2 = world_pos_2 - world_pos_1` then we can calculate `grid_pos_2 = grid_pos_1 + vector_2`. But I do still think we have to use the offset `world_pos_1 - grid_pos_1` to transform the position of `2026` into "world" coordinates.

In the end I added `flip_horizontal` and `rotate_90_cw` to `Grid` (backed by a shared `rearrange` helper), generated all 8 orientations, and checked each one using light `1` as the anchor: compute the relative vectors from `1` to `2` and `3`, verify they land on `2` and `3` in the grid, and once they match, translate `2026` to world coordinates with `anchor_world_pos - anchor_grid_pos`.
