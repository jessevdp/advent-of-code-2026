use advent_of_code_2026::read_input;

fn main() {
    let input = read_input(3);

    let part1result = part1(&input);
    println!("Part 1: {part1result}");
}

fn part1(_input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SQUARE: [&str; 4] = [
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#..#
.....
.....
.#..#
....."#,
        r#".....
.....
.##..
.##..
....."#,
        r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
    ];

    const TWO_SQUARES: [&str; 4] = [
        r#"#..#
.##.
.##.
#..#"#,
        r#"#...#
.....
..#.#
.....
#.#.#"#,
        r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
        r#".##..
.##.#
.....
#.##.
..##."#,
    ];

    const FIVE_SQUARES: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const THIRTY_SQUARES: &str = r#"#####
#####
#####
#####
#####"#;

    #[test]
    fn part_1_matches_examples() {
        for map in ONE_SQUARE {
            assert_eq!(part1(map), 1, "\n\n{map}\n");
        }

        for map in TWO_SQUARES {
            assert_eq!(part1(map), 2, "\n\n{map}\n");
        }

        assert_eq!(part1(FIVE_SQUARES), 5, "\n\n{FIVE_SQUARES}\n");
        assert_eq!(part1(THIRTY_SQUARES), 30, "\n\n{THIRTY_SQUARES}\n");
    }
}
