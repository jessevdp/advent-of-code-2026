# Day 7: Lava Flows

## Part 1

We have different types of "locations":

a location ...
1. with exact coordinates known up front — (`A is at 10606,13707`)
2. at some offset from another reference location — (`B is +17,-161 from A`)
3. halfway between two reference locations — (`D is between E and B`)

We need to find the coordinates of the location named `SHOVEL`.

So we'll need a Map! And some Location types.

Something like: (in Ruby!)

```ruby
class Map
  def initialize
    @locations_by_name = {}
  end

  def [](location_name)
    @locations_by_name[location_name]
  end

  def register(location)
    @locations_by_name[location.name] = location
  end
end

class Location
  def initialize(name:, map:)
    @map = map
    @map.register(self)
  end
end

class KnownLocation
  attr_reader :point
  def initialize(point:, **)
    super(**)
    @point = point
  end
end

class RelativeLocation
  def initialize(reference_location_name:, offset:, **)
    super(**)
    @reference_location_name = reference_location_name
    @offset = offset
  end

  def point
    reference_location.point + @offset # offset is a Vector2D -> to translate the Point
  end

  def reference_location
    # assert map[reference_location_name] exists -> if not: pretty error
    map[@reference_location_name]
  end
end

class BetweenLocation
  def initialize(reference_location_a_name:, reference_location_b_name:, **)
    super(**)
    @reference_location_a_name = reference_location_a_name
    @reference_location_b_name = reference_location_b_name
  end

  def point
    # 2D math to find the midpoint between the 2 locations
  end

  def reference_location_a
    # ...
  end

  def reference_location_b
    # ...
  end
end
```

That way our solution would just become as simple as:

```ruby
# 1. parse all the locations and build the map
map = ???

# 2. resolve the coordinates for SHOVEL
map["SHOVEL"].point
```

We dynamically only calculate the locations that we need to resolve `SHOVEL` and nothing else. Quite elegant!

I do have to watch for loops... (`A` depends on `B` depends on `C` depends on `A` depends on ...) I'm assuming there's no loops in the locations related to `SHOVEL` -> else the puzzle wouldn't be solvable.

### Rustifying my bold plans

And then there's translating this to Rust..! So far I haven't needed a data structure where the collection and the members are linked. The one time I wanted to use something like that my Genie (LLM Agent) advised against it for reasons. Something-something borrow checker. I'm hoping a heap allocated pointer of sorts is going to do the trick...

Else I'll have to resort to a less elegant interface like:

```ruby
point = location.point(map_of_locations)
```

To pass our `Map` around.

### On loop-detection and solvability

(a.k.a -> "Is it possible to know the coordinates of a location given the inputs? And are there no dependency loops in the chain?")

We can just add some metadata to our `Location` interface so we can reason about this separately from the actual calculations. And possibly guard our `Location#point` implementation on that.

```ruby
class Location
  def dependent_locations
    []
  end
end

class RelativeLocation
  def dependent_locations
    [reference_location]
  end
end
```

Using that information I think we can just walk the nodes. And figure out:

1. is there an infinite loop
2. are all the dependencies "known" (part of the Map?) -> for the whole dependency graph of our "edge" / entrypoint (like `SHOVEL`).

And then in `Location#point` -> run those checks and exit early if we know that it is not possible to calculate the thing.

Possibly using a base class for `DynamicLocation` because `KnownLocation` does not need this type of guard.

For now, I think I'm still safe to assume (1) there are no infinite loops, and (2) all required dependencies are known.

## Part 2

It seems like I'm going to need to visually print all the locations. But it also seems that there are some locations that can't be resolved. I first tried a super naive `get("X")` ... but that failed with some `called `Option::unwrap()` on a `None` value` error.

After changing `Location::point` to return `Option<Point>`, 206 of the 609 locations resolved (spanning `x: 9176..=13747`, `y: 10060..=16900`). Plotting those 206 points shows no obvious giant X:

<img src="./plot_single_definition.svg" alt="Resolved locations (single definition per name)" height="300" />

Adding `dependency_names` and scanning the 403 unresolved locations turned up two big surprises:

1. There are **257 missing names** referenced on the right-hand side that never appear on the left-hand side (including `CPFV`, which `X` references).
2. `inputs/day07.txt` has **804 lines**, yet `Map` only has **609 locations** — meaning 195 instructions share a left-hand-side name with another instruction and are currently being overwritten in the `HashMap`!

After updating `Map` to keep all definitions per name (and panic if more than one definition resolves for the same name):

- **230 / 609** locations resolved (up from 206), with **0** conflicts.
- The 24 newly resolved names: `BBHFQT`, `BJB`, `FGKKG`, `FVN`, `FWMFCB`, `GFHMV`, `HRFG`, `HW`, `JCTWWN`, `JDQN`, `MBG`, `MNJDPP`, `PQMV`, `PVNG`, `QGJG`, `QNGR`, `QWK`, `RTB`, `RWHTRM`, `TKTHV`, `TQWQ`, `TV`, `VPSMQ`, `VRRKJH`.
- `X` still resolves to `None` (its only line is `X is between CPFV and VRTKCV`, and `CPFV` never appears on the left-hand side).
- Plotting all 230 resolved points still doesn't show an obvious X:

<img src="./plot_multi_definition.svg" alt="Resolved locations (multiple definitions per name)" height="300" />

### Decomposing location names

Next idea: maybe missing location names can be decomposed into other locations — e.g. splitting `CPFV` into `C`, `P`, `F`, `V` and taking their midpoint (though it's unclear how to disambiguate names that split in multiple ways, like `CP` + `FV` vs. `CPF` + `V`).

First, do all letters of the alphabet have a resolvable location associated with them? No — only 18 single-letter names appear in `inputs/day07.txt` at all (`B, C, D, F, G, H, J, K, M, N, P, Q, R, S, T, V, W, X`). Of those, 13 resolve, 2 (`G`, `X`) have a definition that doesn't resolve yet, and 3 (`J`, `S`, `W`) only appear on the right-hand side.

Checking whether the 293 missing references across all 804 lines decompose cleanly into existing location names:

- **1-letter combos**: only 106 / 293 are buildable from the 13 resolved 1-letter names (135 / 293 from the 15 defined 1-letter names).
- **Composing any of the 609 defined names**: 93 / 293 have **0** decompositions, 91 have 1, 58 have 2, and 51 have 3–8 (`CPFV` has 3: `C+P+F+V`, `C+P+FV`, `C+PF+V`).
- **Composing any of the 230 resolved names**: 153 / 293 have **0** decompositions, 111 have 1, 22 have 2, 6 have 3, 1 has 4 (`CPFV` has 1: `C+P+F+V`).

***So name decomposition looks like a dead end.***

### Inverse rules

Every unresolved location right now fails because it hits one of the 293 names that only appear on the right-hand side of an instruction (never on the left-hand side).

Idea: treat each instruction as an equation with 1, 2, or 3 variables. Whenever all but 1 variable is known, we can solve for the remaining unknown — even if that unknown is on the right-hand side.

Specifically:
- **`relative`** (`Y is +dx,+dy from X`): if `Y` is known, `X = Y - offset`.
- **`between`** (`A is between B and C`): if `A` and `B` are known, `C = A + (A - B)` (adding `Point - Point -> Vector` to `aoc::geometry` will make this cleaner).

We want each rule to be able to resolve (or attempt to resolve) any of the variables referenced in its definition. Tactically, there are two ways to structure this:

1. **Expand each rule into variations** (`Rule::variations`):
   - `KnownRule` stays 1 rule; `RelativeRule` generates its inverse (`-offset`); `BetweenRule` generates 2 reflection/opposite rules (one for each endpoint).
   - *Pros:* Every rule keeps a single target and simple `resolve() -> Option<Point>`. Fits the current `Map` (`Box<dyn Rule>`) closely.
   - *Cons:* Needs an extra rule type for the inverse of `between`, and multiplies the number of rule objects.
2. **Multi-target rules** (`Rule::resolve(&self, target_name: &str) -> Option<Point>`):
   - Each parsed line stays 1 object, indexed in `Map` under all of its variable names (`Rc<dyn Rule>`).
   - *Pros:* No extra rule types; all math for `between` stays in one place.
   - *Cons:* Slightly more branching inside `resolve`.

**Watch out for cycles / infinite recursion:** once rules work in both directions, `A` depends on `B` and `B` depends on `A`. The current recursive design will definitely loop.

- **Bottom-up `known` set:** start with all known rules in a `known` set, then repeatedly resolve remaining rules against `known`. Appealing, except rules would need `known` passed in (which is the design I rejected earlier — I want locations/rules to know their `Map` and resolve through it).
- **Top-down with `visited`:** pass a `visited` list/set (starting empty, hidden behind `map.point(name)`) just to terminate loops ("can't resolve via this path"). Keeps the `Map` back-pointer design intact — probably the way to go.

After implementing multi-target `Rule::resolve(name, visited)` with inverse `RelativeRule` and `BetweenRule` and the `visited` cycle guard:

- **300 / 902** location names now resolve (up from `230 / 609`), with **0** conflicts.
- `X` still resolves to `None`.
- Plotting all 300 resolved points still doesn't show an obvious giant X:

<img src="./plot_inverse_rules.svg" alt="Resolved locations (with inverse rules)" height="300" />

### Aliased location names?

Looking at the rules around `X`:

```text
X is between CPFV and VRTKCV
RRJ is between CPFV and VRTKCV
```

`X` and `RRJ` share the exact same right-hand side, so they must be the same point — even without knowing `CPFV` or `VRTKCV`.

`RRJ` doesn't resolve on its own yet either, but it also shows up in:

```text
WR is between GTMTT and RRJ
WR is between KPHPQC and GTMTT
```

Checking `inputs/day07.txt` for rules with identical right-hand sides (everything after `... is`):
- **49 pairs** (98 lines) share the exact same right-hand side string.
- **60 pairs** (120 lines) match once `between A and B` and `between B and A` are treated as the same.

Next idea: add an `AliasRule { a_name, b_name, map }` to the rules engine that does:

```rust
if name == self.a_name {
    map.resolve_point(&self.b_name, visited)
} else if name == self.b_name {
    map.resolve_point(&self.a_name, visited)
} else {
    None
}
```

Or one that works on an array of alias names:

```rust
if self.names.contains(name) {
    for alias in self.names.except(name) {
        if let Some(point) = map.resolve(alias, visited) {
            return point
        } else {
            continue;
        }
    }
} else {
    None
}
```

And parse out all the possible aliases...

Aside: In `map.resolve_point` we currently `panic!` if a point can be resolved via more than 1 rule. I think we have to relax that a bit to mean "if resolved by more than 1 rule TO DIFFERENT POINTS" -> e.g. to `panic!` if rules disagree.

Back to parsing...

We have to be able to run `eq` checks on the "definition" side of our rules. The right hand side of `A is [between B and C]` so we can match things like:

For `between` rules:

```
A is [between B and C]
D is [between B and C]
E is [between C and B]
```

We would end up with:

```
A is D is E
```

Or:

```
D is A
E is A
```

(which can both be inverted to get `A is D` and `A is E` of course!)

For `relative` rules:

```
A is +2,-3 from B
C is +2,-3 from B
D is +2,-3 from B
```

Gives:
```
A is C is D
```

Our `known` rule duplicates don't need to generate aliases.

But shit... there's also **INVERSE** aliases it seems...

For `relative` rules:

```
A is +2,-3 from B
A is +2,-3 from C
```

Gives:
```
B is C
```

And for `between` rules we can also reason:

```
A is between B and C
A is between B and D
A is between E and B
```

Gives:
```
C is D
C is E
```

Because the same named `A` resolves via the same rule type (`between` or `relative`) relative to locations with different names.

I don't think we can make this variation work though:

```
A is between B and C
A is between D and E
```

Because we don't know if that should resolve to:

```
B is D
C is E
```

OR

```
B is E
C is D
```

(I'm not sure it exists in the input... Hopefully not!)

I also don't know if I can (or need to) support variations of this where the listed unknown is itself an alias. What I mean is something like:

```
A is +2,-3 from B
C is +2,-3 from B

-> C is A

D is between E and C
D is between F and A
```

since C is A, those two rules now share (D, C/A), so:

```
E is F
```

That would mean alias discovery is iterative (repeating until no new aliases are found) rather than a single pass over the raw names...

Maybe I should start with a single pass first — and see if we even need chained aliases later? ...

But what if I could build the "condition" right into the alias rules? That way we can either prove or disprove _potential_ aliasses dynamically later. Each combination of 2 of the same rules spawns N _potential_ alias rules... Or something?


For example:

```
A is +2,-3 from B
C is +2,-3 from B

-> C is A

D is between E and C
D is between F and A
```

Spawns:

```
E is F if A is C   # true because
A is C if E is F   # also true, but already known
A is E if C is F   # false

D is D if E is F and A is C # not useful here but if the second line was not about D but G or smth
```

This is probably very impractical because the amount of _potential_ aliases generated from the amount of rules we already have is roughly:

* between: 325 × 324 / 2 = 52,650 pairs
* relative: 369 × 368 / 2 = 67,896 pairs

I'll probably run into stack overflow errors with my recursion design and even if I get that working it might be slow too? Not very optimal.

Our rules engine, even when expanded to be able to work with inverse rules needs to become way more flexible for this. We need to be able to "merge" rules together and deduplicate them.

Back to my imagined example:

```
A is +2,-3 from B
C is +2,-3 from B
D is between E and C
D is between F and A
```

We can eliminate `C` (because C is A)

```
A: A, C

A is +2,-3 from B
D is between E and A
D is between F and A
```

Then notice that E and F are the same, and merge them:

```
A: A, C
E: E, F

A is +2,-3 from B
D is between E and A
```

and keep on doing that until there's nothing left to merge.

Quite complex...

If I only need 1 level of alias resolution then a single pass will do the trick. No rewriting needed. That's somewhat easier? But how do I figure out if that's enough?

I checked how far alias detection actually gets us on `inputs/day07.txt`:

- Pass 1 finds 133 aliases (merging `X` with `RRJ`, `KPHPQC`, `CDTBG`) and gets us to `374 / 902` resolved names.
- Pass 2 finds 0 new aliases — so chained aliases aren't even a thing here.
- `X` still doesn't resolve.

Every remaining unresolved rule still has 2 or 3 unknowns, so solving one rule at a time hits a dead end.

We need a way to combine multiple rules at once, or something? but how?

### An entirely different appraoch ?

I feel like i'm not going to get this without any help. So I asked my genie to give me a hint without spoiling and it prompted me to look into [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination). And man I don't even know where to start with building that. I see how it might help us here... but I don't understand it enough yet to take a crack at it..
