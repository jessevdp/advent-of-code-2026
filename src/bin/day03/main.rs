use aoc::geometry::Vector;
use aoc::grid::{Grid, GridView};
use aoc::runner;

fn main() {
    runner::run(3, part1, part2);
}

fn part1(input: &str) -> usize {
    let grid = parse_grid(input);

    let mut squares = 0;
    for (point, _) in grid.iter().filter(|&(_, &tile)| tile == Tile::Tree) {
        for size in 1.. {
            let Some(&bottom_right) = grid.get(point + (Vector::DOWN + Vector::RIGHT) * size)
            else {
                break;
            };

            let corners = [
                grid[point + Vector::RIGHT * size],
                grid[point + Vector::DOWN * size],
                bottom_right,
            ];

            if corners.into_iter().all(|tile| tile == Tile::Tree) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(input: &str) -> usize {
    let grid = parse_grid(input);

    let mut squares = 0;
    for (a, _) in grid.iter().filter(|&(_, &tile)| tile == Tile::Tree) {
        'dx: for dx in 1.. {
            'dy: for dy in 0.. {
                let side = Vector { dx, dy };

                let b = a + side;
                let c = b + side.rotate_90_cw();
                let d = c + side.rotate_90_cw().rotate_90_cw();

                let [Some(&b), Some(&c), Some(&d)] = [grid.get(b), grid.get(c), grid.get(d)] else {
                    if dy == 0 {
                        break 'dx;
                    }
                    break 'dy;
                };

                if [b, c, d].into_iter().all(|tile| tile == Tile::Tree) {
                    squares += 1;
                }
            }
        }
    }

    squares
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
