use std::ops::Index;

#[derive(Debug)]
pub struct Grid<T> {
    cells: Vec<Cell<T>>,
    size: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coordinate {
    pub x: isize,
    pub y: isize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell<T> {
    pub coordinate: Coordinate,
    pub value: T,
}

impl<T> Grid<T> {
    pub fn new(size: Size, values: Vec<T>) -> Self {
        assert_eq!(
            values.len(),
            size.width * size.height,
            "value count does not match {size:?}"
        );

        let cells = values
            .into_iter()
            .enumerate()
            .map(|(index, value)| Cell {
                coordinate: Coordinate {
                    x: (index % size.width) as isize,
                    y: (index / size.width) as isize,
                },
                value,
            })
            .collect();

        Self { size, cells }
    }

    pub fn parse(input: &str, parse_cell: impl Fn(char) -> T) -> Self {
        let lines: Vec<_> = input.lines().collect();
        let height = lines.len();
        let width = lines.first().map_or(0, |line| line.chars().count());

        let mut values = Vec::new();

        for (y, line) in lines.iter().enumerate() {
            let line_width = line.chars().count();
            assert_eq!(width, line_width, "row {y} has uneven width");

            for char in line.chars() {
                let value = parse_cell(char);
                values.push(value);
            }
        }

        Self::new(Size { height, width }, values)
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn width(&self) -> usize {
        self.size.width
    }

    pub fn height(&self) -> usize {
        self.size.height
    }

    pub fn get(&self, coordinate: Coordinate) -> Option<&Cell<T>> {
        let x = usize::try_from(coordinate.x).ok()?;
        let y = usize::try_from(coordinate.y).ok()?;

        if x < self.width() && y < self.height() {
            Some(&self.cells[(self.width() * y) + x])
        } else {
            None
        }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Cell<T>> {
        self.cells.iter()
    }
}

impl<T> Index<Coordinate> for Grid<T> {
    type Output = Cell<T>;

    fn index(&self, coordinate: Coordinate) -> &Self::Output {
        let Some(cell) = self.get(coordinate) else {
            panic!("{coordinate:?} out of bounds for {:?}", self.size)
        };
        cell
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a Cell<T>;
    type IntoIter = std::slice::Iter<'a, Cell<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "value count does not match Size { width: 2, height: 2 }")]
    fn new_with_mismatched_size_panics() {
        Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0; 3],
        );
    }

    #[test]
    fn size_returns_size() {
        let size = Size {
            width: 2,
            height: 3,
        };
        let grid = Grid::new(size, vec![0; 6]);

        assert_eq!(grid.size(), size);
    }

    #[test]
    fn width_and_height_return_dimensions() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 3,
            },
            vec![0; 6],
        );

        assert_eq!(grid.width(), 2);
        assert_eq!(grid.height(), 3);
    }

    #[test]
    fn get_returns_cell_at_coordinate() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![0, 1, 2, 3, 4, 5],
        );

        assert_eq!(
            grid.get(Coordinate { x: 0, y: 0 }),
            Some(&Cell {
                coordinate: Coordinate { x: 0, y: 0 },
                value: 0,
            })
        );
        assert_eq!(
            grid.get(Coordinate { x: 2, y: 0 }),
            Some(&Cell {
                coordinate: Coordinate { x: 2, y: 0 },
                value: 2,
            })
        );
        assert_eq!(
            grid.get(Coordinate { x: 0, y: 1 }),
            Some(&Cell {
                coordinate: Coordinate { x: 0, y: 1 },
                value: 3,
            })
        );
        assert_eq!(
            grid.get(Coordinate { x: 2, y: 1 }),
            Some(&Cell {
                coordinate: Coordinate { x: 2, y: 1 },
                value: 5,
            })
        );
    }

    #[test]
    fn get_out_of_bounds_returns_none() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0; 4],
        );

        assert_eq!(grid.get(Coordinate { x: 2, y: 0 }), None);
        assert_eq!(grid.get(Coordinate { x: 0, y: 2 }), None);
        assert_eq!(grid.get(Coordinate { x: -1, y: 0 }), None);
        assert_eq!(grid.get(Coordinate { x: 0, y: -1 }), None);
    }

    #[test]
    fn index_returns_cell_at_coordinate() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        assert_eq!(
            grid[Coordinate { x: 0, y: 0 }],
            Cell {
                coordinate: Coordinate { x: 0, y: 0 },
                value: 0,
            }
        );
        assert_eq!(
            grid[Coordinate { x: 1, y: 0 }],
            Cell {
                coordinate: Coordinate { x: 1, y: 0 },
                value: 1,
            }
        );
        assert_eq!(
            grid[Coordinate { x: 0, y: 1 }],
            Cell {
                coordinate: Coordinate { x: 0, y: 1 },
                value: 2,
            }
        );
        assert_eq!(
            grid[Coordinate { x: 1, y: 1 }],
            Cell {
                coordinate: Coordinate { x: 1, y: 1 },
                value: 3,
            }
        );
    }

    #[test]
    #[should_panic(
        expected = "Coordinate { x: 2, y: 0 } out of bounds for Size { width: 2, height: 3 }"
    )]
    fn index_out_of_bounds_panics() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 3,
            },
            vec![0; 6],
        );

        let _ = grid[Coordinate { x: 2, y: 0 }];
    }

    #[test]
    fn iter_yields_all_cells_in_order() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        let cells: Vec<&Cell<i32>> = grid.iter().collect();

        assert_eq!(
            cells,
            vec![
                &Cell {
                    coordinate: Coordinate { x: 0, y: 0 },
                    value: 0,
                },
                &Cell {
                    coordinate: Coordinate { x: 1, y: 0 },
                    value: 1,
                },
                &Cell {
                    coordinate: Coordinate { x: 0, y: 1 },
                    value: 2,
                },
                &Cell {
                    coordinate: Coordinate { x: 1, y: 1 },
                    value: 3,
                },
            ]
        );
    }

    #[test]
    fn for_loop_iterates_over_grid_references() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        let mut values = Vec::new();
        for cell in &grid {
            values.push(cell.value);
        }

        assert_eq!(values, vec![0, 1, 2, 3]);
        assert_eq!(grid.width(), 2);
    }

    #[test]
    fn parse_builds_grid_from_multiline_string() {
        let input = concat!("abc\n", "def",);
        let grid = Grid::parse(input, |c| c);

        assert_eq!(
            grid.size(),
            Size {
                width: 3,
                height: 2,
            }
        );
        assert_eq!(grid[Coordinate { x: 0, y: 0 }].value, 'a');
        assert_eq!(grid[Coordinate { x: 1, y: 0 }].value, 'b');
        assert_eq!(grid[Coordinate { x: 2, y: 0 }].value, 'c');
        assert_eq!(grid[Coordinate { x: 0, y: 1 }].value, 'd');
        assert_eq!(grid[Coordinate { x: 1, y: 1 }].value, 'e');
        assert_eq!(grid[Coordinate { x: 2, y: 1 }].value, 'f');
    }

    #[test]
    fn parse_handles_trailing_newline() {
        let input = concat!("ab\n", "cd\n",);
        let grid = Grid::parse(input, |c| c);

        assert_eq!(
            grid.size(),
            Size {
                width: 2,
                height: 2,
            }
        );
        assert_eq!(grid[Coordinate { x: 0, y: 0 }].value, 'a');
        assert_eq!(grid[Coordinate { x: 1, y: 1 }].value, 'd');
    }

    #[test]
    fn parse_empty_string_returns_empty_grid() {
        let grid = Grid::parse("", |c| c);

        assert_eq!(
            grid.size(),
            Size {
                width: 0,
                height: 0,
            }
        );
    }

    #[test]
    #[should_panic(expected = "row 1 has uneven width")]
    fn parse_with_uneven_rows_panics() {
        let input = concat!("ab\n", "cde\n", "f",);
        Grid::parse(input, |c| c);
    }
}
