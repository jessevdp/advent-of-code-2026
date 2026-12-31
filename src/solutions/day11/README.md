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

If I instead start from the target output and walk backwards through the program, I don't need ranges or branches at all. Only keeping values that actually produce `2026` will hopefully prune the search space enough.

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

### Back to Ranges, but Backwards

Looking at the backwards candidates on the real input, two things stood out:

1. Every single candidate is unique — so a `HashSet` won't save me from duplicates.
2. They aren't scattered numbers. They form big continuous blocks.

Through the first ~60 instructions in reverse on the real input, it's actually one giant continuous range:

```text
rev  1 (line 177): 1880            (1 value)
rev  6 (line 172): 3491..=3492     (2 values)
rev  8 (line 170): 3712..=3715     (4 values)
rev  9 (line 169): 3712..=3719     (8 values)
rev 16 (line 162): 1641..=1672     (32 values)
rev 59 (line 119): -15208..=50327  (65536 values)
```

It won't *always* stay one continuous range — the 40 location IDs from the puzzle example already have plenty of gaps (`412, 415..=416, 421..=424, ...`). You can see it split and stitch on the example too:

```text
rev 1: 2385                                               | acc = acc + -359
rev 2: 2384..=2385                                        | acc = 4769 - acc if acc < 2385
rev 4: 2380..=2381, 2384..=2385                           | acc = 4765 - acc if acc < 2382
rev 5: 2380, 2383..=2384                                  | acc = acc + 1 if acc > 2380
rev 8: 1544, 1547..=1548, 1553..=1556, 1561..=1562, 1565  | acc = acc + -8 if acc > 1554
```

So I'm back to ranges — just going backwards instead of forwards, starting from `2026`.

Rather than using Rust's built-in `Range` (which isn't `Copy`, so I'd be calling `.clone()` everywhere), I'll make a small custom `Span` struct. That avoids colliding with `Range` and gives me a home for potential helper methods.

To do the work in bulk on spans, I need three pieces:

- **Apply an operation to a span.** `Add(n)` shifts both ends by `n`. `Reflect(n)` mirrors the span around `n / 2`, moving `[start, end]` to `[n - end, n - start]`.
- **Split a span on a condition** into the matching part and the non-matching part (either half might be empty).
- **Stitch neighboring spans back together** between steps, so adjacent pieces don't split into thousands of tiny spans. (Probably by keeping them sorted.)

Here's what undoing a single `if` looks like on a span:

```text
Start
  [5, 10]

Undo: acc = 15 - acc if acc > 8
  if it ran:
    undo (15 - acc):  [5, 10] -> [15 - 10, 15 - 5]
                              -> [5, 10]
    keep acc > 8:     [5, 10] -> [9, 10]

  if skipped:
    keep acc <= 8:    [5, 10] -> [5, 8]

  results:
    [5, 8] and [9, 10]

  stitch neighbors:
    [5, 10]
```

That works on the real input — part 2 finishes in ~4.1 ms!

### No More Constant Sorting

4.1 ms is already plenty fast, but in this first version I transform each `Span` one by one, throw the results into a `Vec`, sort them, and stitch neighbors back together after every instruction.

But why am I sorting at all?

Think of a `SpanSet` not as a bag of random spans, but as one giant range with irregular gaps. Every unconditional operation keeps that order intact across the whole `SpanSet` at once:

- `Add(n)` shifts every span by `n` — the whole `SpanSet` stays sorted.
- `Reflect(n)` mirrors the whole number line around `n / 2`, so every span moves to `[n - end, n - start]` and the spans end up in reverse order. Reverse the `SpanSet` and it's sorted again.

Even on an `if` instruction, both branches stay sorted on their own:

```text
Start
  [1, 3]   [6, 12]   [15, 18]

Undo: acc = acc + 3 if acc < 10
  if it ran:
    shift whole set (- 3):  [-2, 0]   [3, 9]   [12, 15]
    keep acc < 10:          [-2, 0]   [3, 9]

  if skipped:
    keep acc >= 10:         [10, 12]  [15, 18]

  merge the two sorted sets:
    ran:      [-2, 0]   [3, 9]
    skipped:                     [10, 12]   [15, 18]
    merged:   [-2, 0]   [3, 12]             [15, 18]
```

Now I just have two already-sorted `SpanSet`s. Combining them back into one stitched `SpanSet` just means walking through both lists together once, stitching whenever two spans touch. Zero sorting.

That drops part 2 from ~4.1 ms down to ~1.5 ms — nearly 3× faster.

### No Merging Either

Looking closer at `if` instructions, I don't actually need to merge the two branches at all.

Both branches are filtered by the same condition:

- For `acc < 10`, every span in `ran` is strictly `< 10`, and every span in `skipped` is strictly `>= 10`.
- For `acc > 10`, every span in `skipped` is strictly `<= 10`, and every span in `ran` is strictly `> 10`.

The two sides can never overlap or interleave. One entire branch always sits strictly to the left of the other, and the only place two spans can ever touch is the single seam right at the condition threshold.

So instead of collecting `ran` and `skipped` into temporary `Vec`s and merging them element by element, I just stream the left branch straight into the new `SpanSet`, check whether the first span of the right branch touches the last span of the left, and stream the rest of the right branch after it.

That cuts the intermediate allocations completely and drops part 2 under a millisecond (~847 µs).

| Version | Part 2 | Allocs | Grows | Total churned | Peak live |
| --- | ---: | ---: | ---: | ---: | ---: |
| Baseline (sort + stitch) | 4.11 ms | 356 | 804 | 29.17 MB | 6.30 MB |
| `SpanSet` ops + merge | 1.48 ms | 275 | 479 | 19.06 MB | 4.14 MB |
| Seam stitch (no merge, no temp `Vec`s) | 847 µs | 94 | 6 | 11.21 MB | 4.21 MB |
