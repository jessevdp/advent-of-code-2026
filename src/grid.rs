use std::fmt;
use std::ops::Index;

use crate::geometry::Point;

#[derive(Debug, Clone)]
pub struct Grid<T> {
    cells: Vec<Cell<T>>,
    size: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell<T> {
    pub point: Point,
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
                point: Point {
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

    fn index(&self, point: Point) -> Option<usize> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;

        if x < self.width() && y < self.height() {
            Some((self.width() * y) + x)
        } else {
            None
        }
    }

    pub fn get(&self, point: Point) -> Option<&Cell<T>> {
        let index = self.index(point)?;
        Some(&self.cells[index])
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Cell<T>> {
        self.cells.iter()
    }

    pub fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = &Cell<T>>> {
        (0..self.height()).map(move |y| {
            (0..self.width()).map(move |x| {
                &self[Point {
                    x: x as isize,
                    y: y as isize,
                }]
            })
        })
    }

    pub fn columns(&self) -> impl Iterator<Item = impl Iterator<Item = &Cell<T>>> {
        (0..self.width()).map(move |x| {
            (0..self.height()).map(move |y| {
                &self[Point {
                    x: x as isize,
                    y: y as isize,
                }]
            })
        })
    }

    pub fn set(&mut self, point: Point, value: T) {
        if let Some(index) = self.index(point) {
            self.cells[index].value = value
        } else {
            panic!("{point:?} out of bounds for {:?}", self.size)
        }
    }

    pub fn filled(size: Size, value: T) -> Self
    where
        T: Clone,
    {
        Self::new(size, vec![value; size.width * size.height])
    }

    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Grid<U> {
        let cells = self
            .cells
            .into_iter()
            .map(|cell| Cell {
                point: cell.point,
                value: f(cell.value),
            })
            .collect();

        Grid {
            size: self.size,
            cells,
        }
    }

    pub fn flip_horizontal(&self) -> Self
    where
        T: Clone,
    {
        self.rearrange(self.size, |target| Point {
            x: self.width() as isize - 1 - target.x,
            y: target.y,
        })
    }

    pub fn rotate_90_cw(&self) -> Self
    where
        T: Clone,
    {
        let new_size = Size {
            width: self.height(),
            height: self.width(),
        };

        self.rearrange(new_size, |target| Point {
            x: target.y,
            y: self.height() as isize - 1 - target.x,
        })
    }

    fn rearrange(&self, new_size: Size, mut source_for_target: impl FnMut(Point) -> Point) -> Self
    where
        T: Clone,
    {
        assert_eq!(
            new_size.width * new_size.height,
            self.cells.len(),
            "new size {new_size:?} does not match {:?}",
            self.size
        );

        let mut cells = Vec::new();
        let height = new_size.height as isize;
        let width = new_size.width as isize;

        for y in 0..height {
            for x in 0..width {
                let target = Point { x, y };
                let source = source_for_target(target);
                let cell = Cell {
                    point: target,
                    value: self[source].value.clone(),
                };
                cells.push(cell);
            }
        }

        Self {
            size: new_size,
            cells,
        }
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = Cell<T>;

    fn index(&self, point: Point) -> &Self::Output {
        let Some(cell) = self.get(point) else {
            panic!("{point:?} out of bounds for {:?}", self.size)
        };
        cell
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.size.width == 0 {
            return Ok(());
        }

        for (y, row) in self.cells.chunks(self.size.width).enumerate() {
            if y > 0 {
                writeln!(f)?;
            }
            for cell in row {
                write!(f, "{}", cell.value)?;
            }
        }

        Ok(())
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
    fn get_returns_cell_at_point() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![0, 1, 2, 3, 4, 5],
        );

        assert_eq!(
            grid.get(Point { x: 0, y: 0 }),
            Some(&Cell {
                point: Point { x: 0, y: 0 },
                value: 0,
            })
        );
        assert_eq!(
            grid.get(Point { x: 2, y: 0 }),
            Some(&Cell {
                point: Point { x: 2, y: 0 },
                value: 2,
            })
        );
        assert_eq!(
            grid.get(Point { x: 0, y: 1 }),
            Some(&Cell {
                point: Point { x: 0, y: 1 },
                value: 3,
            })
        );
        assert_eq!(
            grid.get(Point { x: 2, y: 1 }),
            Some(&Cell {
                point: Point { x: 2, y: 1 },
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

        assert_eq!(grid.get(Point { x: 2, y: 0 }), None);
        assert_eq!(grid.get(Point { x: 0, y: 2 }), None);
        assert_eq!(grid.get(Point { x: -1, y: 0 }), None);
        assert_eq!(grid.get(Point { x: 0, y: -1 }), None);
    }

    #[test]
    fn index_returns_cell_at_point() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        assert_eq!(
            grid[Point { x: 0, y: 0 }],
            Cell {
                point: Point { x: 0, y: 0 },
                value: 0,
            }
        );
        assert_eq!(
            grid[Point { x: 1, y: 0 }],
            Cell {
                point: Point { x: 1, y: 0 },
                value: 1,
            }
        );
        assert_eq!(
            grid[Point { x: 0, y: 1 }],
            Cell {
                point: Point { x: 0, y: 1 },
                value: 2,
            }
        );
        assert_eq!(
            grid[Point { x: 1, y: 1 }],
            Cell {
                point: Point { x: 1, y: 1 },
                value: 3,
            }
        );
    }

    #[test]
    #[should_panic(
        expected = "Point { x: 2, y: 0 } out of bounds for Size { width: 2, height: 3 }"
    )]
    fn index_out_of_bounds_panics() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 3,
            },
            vec![0; 6],
        );

        let _ = grid[Point { x: 2, y: 0 }];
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
                    point: Point { x: 0, y: 0 },
                    value: 0,
                },
                &Cell {
                    point: Point { x: 1, y: 0 },
                    value: 1,
                },
                &Cell {
                    point: Point { x: 0, y: 1 },
                    value: 2,
                },
                &Cell {
                    point: Point { x: 1, y: 1 },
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
        assert_eq!(grid[Point { x: 0, y: 0 }].value, 'a');
        assert_eq!(grid[Point { x: 1, y: 0 }].value, 'b');
        assert_eq!(grid[Point { x: 2, y: 0 }].value, 'c');
        assert_eq!(grid[Point { x: 0, y: 1 }].value, 'd');
        assert_eq!(grid[Point { x: 1, y: 1 }].value, 'e');
        assert_eq!(grid[Point { x: 2, y: 1 }].value, 'f');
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
        assert_eq!(grid[Point { x: 0, y: 0 }].value, 'a');
        assert_eq!(grid[Point { x: 1, y: 1 }].value, 'd');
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

    #[test]
    fn set_updates_cell_value_at_point() {
        let mut grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        grid.set(Point { x: 1, y: 0 }, 99);

        assert_eq!(
            grid[Point { x: 1, y: 0 }],
            Cell {
                point: Point { x: 1, y: 0 },
                value: 99,
            }
        );
        assert_eq!(grid[Point { x: 0, y: 0 }].value, 0);
    }

    #[test]
    #[should_panic(
        expected = "Point { x: 2, y: 0 } out of bounds for Size { width: 2, height: 3 }"
    )]
    fn set_out_of_bounds_panics() {
        let mut grid = Grid::new(
            Size {
                width: 2,
                height: 3,
            },
            vec![0; 6],
        );

        grid.set(Point { x: 2, y: 0 }, 42);
    }

    #[test]
    fn filled_populates_all_cells_with_value() {
        let grid = Grid::filled(
            Size {
                width: 2,
                height: 3,
            },
            7,
        );

        assert_eq!(
            grid.size(),
            Size {
                width: 2,
                height: 3,
            }
        );
        assert!(grid.iter().all(|cell| cell.value == 7));
    }

    #[test]
    fn map_transforms_all_values_and_preserves_points() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![1, 2, 3, 4],
        );

        let doubled = grid.map(|v| v * 2);

        assert_eq!(
            doubled.size(),
            Size {
                width: 2,
                height: 2,
            }
        );
        assert_eq!(
            doubled[Point { x: 0, y: 0 }],
            Cell {
                point: Point { x: 0, y: 0 },
                value: 2,
            }
        );
        assert_eq!(
            doubled[Point { x: 1, y: 1 }],
            Cell {
                point: Point { x: 1, y: 1 },
                value: 8,
            }
        );
    }

    #[test]
    fn flip_horizontal_reverses_each_row() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let flipped = grid.flip_horizontal();

        assert_eq!(
            flipped.size(),
            Size {
                width: 3,
                height: 2,
            }
        );
        assert_eq!(flipped[Point { x: 0, y: 0 }].value, 3);
        assert_eq!(flipped[Point { x: 1, y: 0 }].value, 2);
        assert_eq!(flipped[Point { x: 2, y: 0 }].value, 1);
        assert_eq!(flipped[Point { x: 0, y: 1 }].value, 6);
        assert_eq!(flipped[Point { x: 1, y: 1 }].value, 5);
        assert_eq!(flipped[Point { x: 2, y: 1 }].value, 4);
    }

    #[test]
    fn rotate_90_cw_rotates_grid_and_swaps_dimensions() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let rotated = grid.rotate_90_cw();

        assert_eq!(
            rotated.size(),
            Size {
                width: 2,
                height: 3,
            }
        );
        assert_eq!(rotated[Point { x: 0, y: 0 }].value, 4);
        assert_eq!(rotated[Point { x: 1, y: 0 }].value, 1);
        assert_eq!(rotated[Point { x: 0, y: 1 }].value, 5);
        assert_eq!(rotated[Point { x: 1, y: 1 }].value, 2);
        assert_eq!(rotated[Point { x: 0, y: 2 }].value, 6);
        assert_eq!(rotated[Point { x: 1, y: 2 }].value, 3);
    }

    #[test]
    fn rows_yields_each_row_of_cells_in_order() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let rows: Vec<Vec<&Cell<i32>>> = grid.rows().map(|row| row.collect()).collect();

        assert_eq!(
            rows,
            vec![
                vec![
                    &Cell {
                        point: Point { x: 0, y: 0 },
                        value: 1,
                    },
                    &Cell {
                        point: Point { x: 1, y: 0 },
                        value: 2,
                    },
                    &Cell {
                        point: Point { x: 2, y: 0 },
                        value: 3,
                    },
                ],
                vec![
                    &Cell {
                        point: Point { x: 0, y: 1 },
                        value: 4,
                    },
                    &Cell {
                        point: Point { x: 1, y: 1 },
                        value: 5,
                    },
                    &Cell {
                        point: Point { x: 2, y: 1 },
                        value: 6,
                    },
                ],
            ]
        );
    }

    #[test]
    fn rows_on_empty_grid_is_empty() {
        let grid: Grid<i32> = Grid::new(
            Size {
                width: 0,
                height: 0,
            },
            vec![],
        );

        assert_eq!(grid.rows().count(), 0);
    }

    #[test]
    fn columns_yields_each_column_of_cells_in_order() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let columns: Vec<Vec<&Cell<i32>>> = grid.columns().map(|column| column.collect()).collect();

        assert_eq!(
            columns,
            vec![
                vec![
                    &Cell {
                        point: Point { x: 0, y: 0 },
                        value: 1,
                    },
                    &Cell {
                        point: Point { x: 0, y: 1 },
                        value: 4,
                    },
                ],
                vec![
                    &Cell {
                        point: Point { x: 1, y: 0 },
                        value: 2,
                    },
                    &Cell {
                        point: Point { x: 1, y: 1 },
                        value: 5,
                    },
                ],
                vec![
                    &Cell {
                        point: Point { x: 2, y: 0 },
                        value: 3,
                    },
                    &Cell {
                        point: Point { x: 2, y: 1 },
                        value: 6,
                    },
                ],
            ]
        );
    }

    #[test]
    fn columns_on_empty_grid_is_empty() {
        let grid: Grid<i32> = Grid::new(
            Size {
                width: 0,
                height: 0,
            },
            vec![],
        );

        assert_eq!(grid.columns().count(), 0);
    }
}
