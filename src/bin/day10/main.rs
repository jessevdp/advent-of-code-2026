use aoc::geometry::{Rect, Vector};
use aoc::runner;

use aoc::grid::{Grid, GridView};

fn main() {
    runner::run(10, part1, part2);
}

fn part1(input: &str) -> usize {
    let mut instruction_counts = Vec::<usize>::new();

    for region_map in input.split("\n\n") {
        let grid = Grid::parse(region_map, |char| char);

        let dividers: Vec<_> = grid
            .columns()
            .enumerate()
            .filter_map(|(i, column)| {
                column
                    .into_iter()
                    .all(|(_, &char)| char == '#')
                    .then_some(i as isize)
            })
            .collect();

        let subgrids = dividers.windows(2).map(|pair| {
            let x_range = (pair[0] + 1)..pair[1];
            let y_range = 1..(grid.height() as isize - 1);

            grid.slice(Rect::from_ranges(x_range, y_range))
        });

        instruction_counts.push(subgrids.map(|subgrid| shortest_route(&subgrid)).sum());
    }

    instruction_counts.into_iter().product()
}

fn shortest_route(subgrid: &impl GridView<Item = char>) -> usize {
    let start = subgrid
        .iter()
        .find(|&(_, &c)| c == '@')
        .map(|(point, _)| point)
        .unwrap();

    let target = subgrid
        .iter()
        .find(|&(_, &c)| c == 'S')
        .map(|(point, _)| point)
        .unwrap();

    aoc::pathfinding::shortest_path_with_heuristic(
        start,
        |&point| {
            [Vector::UP, Vector::DOWN, Vector::LEFT, Vector::RIGHT]
                .into_iter()
                .filter_map(move |direction| {
                    let neighbor = point + direction;
                    subgrid
                        .get(neighbor)
                        .is_some_and(|&c| c != '#')
                        .then_some((neighbor, 1))
                })
        },
        |point| point.manhattan_distance_to(target),
        |point| *point == target,
    )
    .unwrap()
    .cost()
}

fn part2(_input: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const REGION_2: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const REGION_3: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_matches_region_1() {
        assert_eq!(part1(REGION_1), 28);
    }

    #[test]
    fn part1_matches_region_2() {
        assert_eq!(part1(REGION_2), 36);
    }

    #[test]
    fn part1_matches_region_3() {
        assert_eq!(part1(REGION_3), 48);
    }

    #[test]
    fn part1_matches_example() {
        let example = format!("{REGION_1}\n\n{REGION_2}\n\n{REGION_3}");
        assert_eq!(part1(&example), 48384);
    }
}
