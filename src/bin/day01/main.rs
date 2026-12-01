use advent_of_code_2026::read_input;
use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = read_input(1);
    let result = part1(&input);
    println!("{result}")
}

fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let id = line.parse::<u64>().expect("should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_id, count)| Reverse(count));

    pairs
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part_1_finds_top_ids() {
        assert_eq!(part1(EXAMPLE), 186276);
    }
}
