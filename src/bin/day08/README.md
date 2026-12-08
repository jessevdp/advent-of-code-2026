# Day 8: Word Pass

## Part 1

Simple enough! Not much to say... just follow the instructions. Dodge the "off by one" traps... And we're done. A simple loop works fine.

## Part 2

OK... I let the solution from part 1 crank on part 2 for a bit but... Was met with the friendly error "Your system has run out of application memory". Lol.

So how do we do this efficiently?

Maybe brute force still works if I slice away the part of the string we don't need any longer. Since we only need to keep anything after `n` in memory. But even then -> it would take too much time to calculate it all.

I need to look into "Math" I think. There must be some formula since the "function" at each iteration is pretty simple and straight forwards. But how?

I know the rough approach I need to take:

1. Take position 60 in the final string (1-based). It holds d.
2. Which step wrote position 60?
3. During that step, which earlier position was copied into 60?
4. Repeat from that earlier position. Where does it end?

I just don't exactly know how to do it yet... But breaking it down into 2 rough things to figure out will help.

### Which step wrote a position?

I think part of the clue is figuring out how to calculate at what value of `n` the length of the string _would_ be long enough to contain the password. I thought about building that for part 1 but decided against it because... not needed and just breaking out of the loop was good enough.

Let's take the example:

```
Seed: abcde
Password start: 60
Password length: 8
```

* The seed starts out as `5` characters long.
* For every `n`, it grows by `n` characters.

```
1:  1     =  1
2:  1 + 2 =  3
3:  3 + 3 =  6
4:  6 + 4 = 10
5: 10 + 5 = 15
6: 15 + 6 = 21
```

These are [Triangular numbers](https://en.wikipedia.org/wiki/Triangular_number). We just need to reverse it.

I had to google the formula:

```rust
let x = 21;
let n = (((8 * x) + 1).sqrt() - 1) / 2;
```

That only works for exact numbers in the sequence (like `21`). For anything in between, the square root isn't a whole number.

The password ends at (exclusive) index `59 + 8 = 67`, so the string needs to be at least `67` letters long. That means it has to grow `67 - 5 = 62` letters. Which means we need to go until ... `n = 11` (checked using part 1's loop):

```
start index: 59
length: 8
end index (exclusive): 67

n: 11
final seed length: 71
seed grew: 71 - 5 = 66
```

Actually... that formula does help. Rounding up with `.div_ceil` seems to be right?

```rust
let grow: u64 = 62;
let n = (((8 * grow) + 1).isqrt() - 1).div_ceil(2);
// -> 11
```

Except it isn't: it's wrong for `grow = 4, 7, 11, 12, ...`. `isqrt` rounds down first...

Instead: guess with integer math, then correct it if the guess falls short:

```rust
let mut n = ((8 * grow + 1).isqrt() - 1) / 2;
if n * (n + 1) / 2 < grow { // if triangular number at N < what we're looking for, we must be off by 1
    n += 1;
}
```

Pulling the two formulas out into tiny helpers keeps them separate from the puzzle logic. The inverse is called the _triangular root_. We round it up because we want the first step that's long enough:

```rust
fn triangular_number(n: usize) -> usize {
    n * (n + 1) / 2
}

fn triangular_root_ceil(t: usize) -> usize {
    let n = ((8 * t + 1).isqrt() - 1) / 2;
    if triangular_number(n) < t { n + 1 } else { n }
}
```

Wrapped up into:

```rust
fn main() {
    let raw_seed = "abcde".to_string();
    let seed = Seed { initial: raw_seed };
    println!("n: {}", seed.step_for_index(100000000000000 + 60 - 1 + 8 - 1));
    // -> "n: 14142136"
    println!("n: {}", seed.step_for_index(60 - 1 + 8 - 1));
    // -> "n: 11"
}

struct Seed {
  initial: String,
}

impl Seed {
    fn step_for_index(&self, i: usize) -> usize {
        if i < self.initial.len() {
            0
        } else {
            triangular_root_ceil(i + 1 - self.initial.len())
        }
    }
}
```

### During a step, which earlier position will be copied for a given index?

OK so ... given that we now can derive the step at which a given index will be written... We need to know what position that step would copy the letter from during that step.

For example:

```
Seed: abcde

Step 1:
abcde
^    v
abcdea

Step 2:
abcdea
 ^^   vv
abcdeacb

Step 3:
abcdeacb
  ^^^   vvv
abcdeacbedc
   ^     ^
   ^     ^
   ^     ^
   ^     ^
   3     9
```

The letter at index `9`, is written during step 3. It is copied from index `3`.

Step 3 copies indices `2-4` to indices `8-10` in reverse order.

```
4 ->  8
3 ->  9
2 -> 10
```

Generically:

```
from_start = n - 1
from_end = from_start + n - 1
to_end = lenght_at_step(n) - 1
to_start = to_end - n + 1
i_offset = i - to_start
source_i = from_end - i_offset
```
