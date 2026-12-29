# Day 11: Sprawling Warehouse

## Part 1

OK so part 1 is easy. I've just saved the input file as Ruby. Added 2 lines. Ran with whatever version of Ruby ships with MacOS these days (ruby 2.6.10p210) and that totally worked lol.

```ruby
acc = 2026

# <contents of the puzzle input>

puts acc
```

(I later wired up part 1 in Rust too while building out the types for part 2.)

## Part 2

Started with a mini version of the puzzle:

```ruby
acc = acc + 3 if acc < 10
acc = 20 - acc
acc = 15 - acc if acc > 8
```

I think I need to split this into two separate problems:

1. Which branches through the program can actually exist?
2. For each branch, which input gives the output I want?

For figuring out the branches, I can track ranges of possible `acc` values as they split on `if` conditions and transform on each instruction. Here is an ASCII version of what I worked out on paper:

```text
Start
  [-∞, +∞]

Line 1: acc = acc + 3 if acc < 10
  Split (acc < 10):
    [-∞, +∞]
      yes: [-∞, 9]
      no:  [10, +∞]

  Transform (acc + 3):
    yes [-∞, 9] -> [-∞ + 3, 9 + 3]  (ran 1)
                   [-∞, 12]

    no  [10, +∞]                    (ran -)

Line 2: acc = 20 - acc
  Transform (20 - acc):
    [-∞, 12] -> [20 - -∞, 20 - 12]  (ran 1, 2)
                [+∞, 8]
                [8, +∞]

    [10, +∞] -> [20 - 10, 20 - +∞]  (ran 2)
                [10, -∞]
                [-∞, 10]

Line 3: acc = 15 - acc if acc > 8
  Split (acc > 8):
    [8, +∞]
      yes: [9, +∞]
      no:  [8, 8]

    [-∞, 10]
      yes: [9, 10]
      no:  [-∞, 8]

  Transform (15 - acc):
    yes [9, +∞] -> [15 - 9, 15 - +∞]  (ran 1, 2, 3)
                   [6, -∞]
                   [-∞, 6]

    no  [8, 8]                        (ran 1, 2)

    yes [9, 10] -> [15 - 9, 15 - 10]  (ran 2, 3)
                   [6, 5]
                   [5, 6]

    no  [-∞, 8]                       (ran 2)
```

That gives me 4 branches with partially overlapping output ranges:

- Lines 1, 2, 3 — `acc` ends in `[-∞, 6]`
- Lines 1, 2 — `acc` ends in `[8, 8]`
- Lines 2, 3 — `acc` ends in `[5, 6]`
- Line 2 — `acc` ends in `[-∞, 8]`

If I want all inputs that produce `5`, branch 2 drops out right away because `[8, 8]` doesn't contain `5`.

The other 3 branches I can solve on paper by isolating `x`:

```text
Branch 1 (lines 1, 2, 3):
  5 = 15 - (20 - (x + 3))
  5 - 15 = -(20 - (x + 3))
  5 - 15 = -20 + (x + 3)
  5 - 15 + 20 = x + 3
  5 - 15 + 20 - 3 = x
  7 = x

Branch 3 (lines 2, 3):
  5 = 15 - (20 - x)
  5 - 15 = -(20 - x)
  5 - 15 = -20 + x
  5 - 15 + 20 = x
  10 = x

Branch 4 (line 2):
  5 = 20 - x
  5 - 20 = -x
  -15 = -x
  15 = x
```

Balancing a formula like that is fine on paper, but I don't want to write an equation balancer in code. Instead, I can keep treating each branch as a sequence of instructions: walk through them in reverse order and undo each instruction one by one.

There are only two instruction forms:

- `acc = acc + N` — easy, just undo with `acc = acc - N`.
- `acc = N - acc` — this one tripped me up for a bit. Trying it with actual numbers (`5` → `15 - 5 = 10`, then `15 - 10 = 5`) made it click: `N - (N - acc) = acc`, so `acc = N - acc` is its own inverse. You don't even have to change it.

Actually, since part 2 only asks *how many* location IDs produce `2026` — not the IDs themselves — I wouldn't even need to solve each branch. Every branch has one input for each output in its range, so I could just track the output ranges, filter to the ones containing `2026`, and count them.

### Going Backwards Instead

While thinking through how to model ranges and branches, I got worried about the number of branches going forwards. The 12-line example has 8 `if` statements (up to `2^8 = 256` branches for only 40 matching location IDs, according to the puzzle description), and my real input has 92 `if` statements — up to `2^92` (~5 octillion? — 5 billion billion billion) branches. Not saying the number of *possible* branches even approaches that theoretical maximum, but even a tiny fraction of it is still way too many.

If I instead start from the target output and walk backwards through the program, I don't need ranges or branches at all. Instead of tracking ranges for every possible output, I only keep values that can actually produce the target.

Walking backwards from `5` on the 3-line example, one instruction at a time:

**Start:** `{ 5 }`

**Undo line 3 (`acc = 15 - acc if acc > 8`):**

For `acc` to end at `5`, there are two possibilities for what it was before line 3:

- If line 3 ran: `prev = 15 - 5 = 10`. Does `10` pass `acc > 8`? Yes → keep `10`.
- If line 3 was skipped: `prev = 5`. Does `5` *fail* `acc > 8`? Yes → keep `5`.

Candidates: `{ 10, 5 }`

**Undo line 2 (`acc = 20 - acc`):**

Unconditional, so every candidate must have run it:

- `10` → `20 - 10 = 10`
- `5` → `20 - 5 = 15`

Candidates: `{ 10, 15 }`

**Undo line 1 (`acc = acc + 3 if acc < 10`):**

- From `10`:
  - If it ran: `10 - 3 = 7`. Passes `acc < 10`? Yes → keep `7`.
  - If skipped: `10`. Fails `acc < 10`? Yes → keep `10`.
- From `15`:
  - If it ran: `15 - 3 = 12`. Passes `acc < 10`? No → drop.
  - If skipped: `15`. Fails `acc < 10`? Yes → keep `15`.

Candidates: `{ 7, 10, 15 }`

Even though I solved part 1 by running the input as Ruby, I'm going to wire up part 1 in Rust too now that I'm building `Program`, `Instruction`, `Operation`, and `Condition` anyway.

Shit — this works on the example from the puzzle description (finds all 40 location IDs), but on the real input the candidate list blows up too. Halfway through the 177 instructions there are already millions of candidates in memory and it just keeps growing until you kill it (or run out of RAM).
