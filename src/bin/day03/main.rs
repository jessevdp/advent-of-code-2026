use aoc::geometry::Vector;
use aoc::grid::Grid;
use aoc::input;

fn main() {
    let input = input::read(3);

    let part1result = part1(&input);
    println!("Part 1: {part1result}");

    let part2result = part2(&input);
    println!("Part 2: {part2result}");
}

fn part1(input: &str) -> usize {
    let grid = parse_grid(input);

    let mut squares = 0;
    for cell in grid.iter().filter(|c| c.value == Tile::Tree) {
        for size in 1.. {
            let Some(bottom_right) = grid.get(cell.point + (Vector::DOWN + Vector::RIGHT) * size)
            else {
                break;
            };

            let corners = [
                &grid[cell.point + Vector::RIGHT * size],
                &grid[cell.point + Vector::DOWN * size],
                bottom_right,
            ];

            if corners.iter().all(|c| c.value == Tile::Tree) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(_input: &str) -> usize {
    todo!()
}

fn parse_grid(input: &str) -> Grid<Tile> {
    Grid::parse(input, |c| match c {
        '#' => Tile::Tree,
        '.' => Tile::Ground,
        _ => {
            panic!("unknown map tile {c:?}")
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Ground,
    Tree,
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

    const PART2_ONE_SQUARE: [&str; 4] = [
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#...
....#
.....
#....
...#."#,
        r#"..#..
.....
#...#
.....
..#.."#,
        r#"....#..
.......
#......
.......
......#
.......
..#...."#,
    ];

    const SIX_SQUARES: [&str; 2] = [
        r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
        r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
    ];

    const PART2_FIVE_SQUARES: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    const ONE_HUNDRED_NINETY_SIX_SQUARES: &str = r#"#######
#######
#######
#######
#######
#######
#######"#;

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

    #[test]
    fn part_2_matches_examples() {
        for map in PART2_ONE_SQUARE {
            assert_eq!(part2(map), 1, "\n\n{map}\n");
        }

        for map in SIX_SQUARES {
            assert_eq!(part2(map), 6, "\n\n{map}\n");
        }

        assert_eq!(part2(PART2_FIVE_SQUARES), 5, "\n\n{PART2_FIVE_SQUARES}\n");
        assert_eq!(
            part2(ONE_HUNDRED_NINETY_SIX_SQUARES),
            196,
            "\n\n{ONE_HUNDRED_NINETY_SIX_SQUARES}\n"
        );
    }
}
