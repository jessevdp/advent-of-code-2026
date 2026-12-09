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

