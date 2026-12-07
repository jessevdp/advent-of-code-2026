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
