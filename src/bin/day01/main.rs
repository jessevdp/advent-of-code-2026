use advent_of_code_2026::read_input;
use std::collections::HashMap;

fn main() {
    let input = read_input(1);

    let part1result = part1(&input);
    println!("Part 1: {part1result}");

    let part2result = part2(&input);
    println!("Part 2: {part2result}");
}

fn part1(input: &str) -> u64 {
    let ids = input_to_ids(input);
    let mut sorted_ids = sort_ids(&ids);

    sorted_ids.reverse();

    sorted_ids.into_iter().take(3).product::<u64>()
}

fn part2(input: &str) -> u64 {
    let ids = input_to_ids(input);
    let sorted_ids = sort_ids(&ids);

    sorted_ids.into_iter().take(3).product::<u64>()
}

fn input_to_ids(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|line| line.parse::<u64>().expect("should be a number"))
        .collect()
}

fn sort_ids(ids: &Vec<u64>) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_id, count)| count);

    pairs.into_iter().map(|(id, _count)| id).collect()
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

    #[test]
    fn part_2_finds_bottom_ids() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
