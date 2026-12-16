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

