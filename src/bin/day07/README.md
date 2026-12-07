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

![Resolved locations (single definition per name)](./plot_single_definition.svg)

Adding `dependency_names` and scanning the 403 unresolved locations turned up two big surprises:

1. There are **257 missing names** referenced on the right-hand side that never appear on the left-hand side (including `CPFV`, which `X` references).
2. `inputs/day07.txt` has **804 lines**, yet `Map` only has **609 locations** — meaning 195 instructions share a left-hand-side name with another instruction and are currently being overwritten in the `HashMap`!
