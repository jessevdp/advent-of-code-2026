use aoc::runner;

fn main() {
    runner::run(8, part1, part2);
}

fn part1(input: &str) -> String {
    let lines: Vec<_> = input.lines().collect();
    let mut seed: Vec<_> = lines[0].strip_prefix("Seed: ").unwrap().chars().collect();
    let start = lines[1]
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let length = lines[2]
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let end = start + length;

    for n in 1.. {
        if seed.len() >= end {
            break;
        }

        for i in 0..n {
            seed.push(seed[(n - 1) + n - i - 1]);
        }
    }

    seed[start..end].iter().collect::<String>()
}

fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
