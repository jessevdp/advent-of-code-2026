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

