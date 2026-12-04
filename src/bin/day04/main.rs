use aoc::runner;

fn main() {
    runner::run(4, part1, part2);
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(Barcode::parse)
        .map(|b| b.min_reprinting_cost())
        .sum()
}

fn part2(input: &str) -> usize {
    let joined_input = input.replace("\n", "");
    let barcode = Barcode::parse(&joined_input);

    barcode.min_reprinting_cost()
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct Barcode {
    pub parts: Vec<Color>,
}

impl Barcode {
    fn parse(line: &str) -> Self {
        let parts = line.trim().chars().map(Color::parse).collect();

        Self { parts }
    }

    fn len(&self) -> usize {
        self.parts.len()
    }

    fn min_reprinting_cost(&self) -> usize {
        'k: for k in 1..=self.len() {
            'slot: for slot in 0..k {
                let parts = self.parts[slot..].iter().step_by(k);
                let mut known = parts.filter(|p| !matches!(p, Color::Any));

                let Some(first) = known.next() else {
                    continue 'slot;
                };

                if known.any(|p| p != first) {
                    continue 'k;
                };
            }

            return k;
        }

        self.len()
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Any,
}

impl Color {
    fn parse(char: char) -> Self {
        match char {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            '?' => Self::Any,
            _ => panic!("unexpected barcode color: {char:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const PART2_EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_matches_individual_examples() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }

    #[test]
    fn part1_matches_example_total() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(PART2_EXAMPLE), 16);
    }
}
