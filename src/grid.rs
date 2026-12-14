use std::fmt;
use std::ops::Index;

use crate::geometry::{Point, Size};

#[derive(Debug, Clone)]
pub struct Grid<T> {
    values: Vec<T>,
    size: Size,
}

impl<T> Grid<T> {
    pub fn new(size: Size, values: Vec<T>) -> Self {
        assert_eq!(
            values.len(),
            size.width * size.height,
            "value count does not match {size:?}"
        );

        Self { size, values }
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

    pub fn get(&self, point: Point) -> Option<&T> {
        let index = self.index(point)?;
        Some(&self.values[index])
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            width: self.width(),
            inner: self.values.iter().enumerate(),
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = (Point, &T)>> {
        (0..self.height()).map(move |y| {
            (0..self.width()).map(move |x| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, &self[point])
            })
        })
    }

    pub fn columns(&self) -> impl Iterator<Item = impl Iterator<Item = (Point, &T)>> {
        (0..self.width()).map(move |x| {
            (0..self.height()).map(move |y| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, &self[point])
            })
        })
    }

    pub fn set(&mut self, point: Point, value: T) {
        if let Some(index) = self.index(point) {
            self.values[index] = value;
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

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Grid<U> {
        let values = self.values.into_iter().map(f).collect();

        Grid {
            size: self.size,
            values,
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
            self.values.len(),
            "new size {new_size:?} does not match {:?}",
            self.size
        );

        let mut values = Vec::new();
        let height = new_size.height as isize;
        let width = new_size.width as isize;

        for y in 0..height {
            for x in 0..width {
                let target = Point { x, y };
                let source = source_for_target(target);
                values.push(self[source].clone());
            }
        }

        Self {
            size: new_size,
            values,
        }
    }
}

pub struct Iter<'a, T> {
    width: usize,
    inner: std::iter::Enumerate<std::slice::Iter<'a, T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = (Point, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        let (index, value) = self.inner.next()?;
        let point = Point {
            x: (index % self.width) as isize,
            y: (index / self.width) as isize,
        };
        Some((point, value))
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    fn index(&self, point: Point) -> &Self::Output {
        let Some(value) = self.get(point) else {
            panic!("{point:?} out of bounds for {:?}", self.size)
        };
        value
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.size.width == 0 {
            return Ok(());
        }

        for (y, row) in self.values.chunks(self.size.width).enumerate() {
            if y > 0 {
                writeln!(f)?;
            }
            for value in row {
                write!(f, "{value}")?;
            }
        }

        Ok(())
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = (Point, &'a T);
    type IntoIter = Iter<'a, T>;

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
    fn get_returns_value_at_point() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![0, 1, 2, 3, 4, 5],
        );

        assert_eq!(grid.get(Point { x: 0, y: 0 }), Some(&0));
        assert_eq!(grid.get(Point { x: 2, y: 0 }), Some(&2));
        assert_eq!(grid.get(Point { x: 0, y: 1 }), Some(&3));
        assert_eq!(grid.get(Point { x: 2, y: 1 }), Some(&5));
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
    fn index_returns_value_at_point() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        assert_eq!(grid[Point { x: 0, y: 0 }], 0);
        assert_eq!(grid[Point { x: 1, y: 0 }], 1);
        assert_eq!(grid[Point { x: 0, y: 1 }], 2);
        assert_eq!(grid[Point { x: 1, y: 1 }], 3);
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
    fn iter_yields_all_points_and_values_in_order() {
        let grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        let entries: Vec<(Point, &i32)> = grid.iter().collect();

        assert_eq!(
            entries,
            vec![
                (Point { x: 0, y: 0 }, &0),
                (Point { x: 1, y: 0 }, &1),
                (Point { x: 0, y: 1 }, &2),
                (Point { x: 1, y: 1 }, &3),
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
        for (_, value) in &grid {
            values.push(*value);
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
        assert_eq!(grid[Point { x: 0, y: 0 }], 'a');
        assert_eq!(grid[Point { x: 1, y: 0 }], 'b');
        assert_eq!(grid[Point { x: 2, y: 0 }], 'c');
        assert_eq!(grid[Point { x: 0, y: 1 }], 'd');
        assert_eq!(grid[Point { x: 1, y: 1 }], 'e');
        assert_eq!(grid[Point { x: 2, y: 1 }], 'f');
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
        assert_eq!(grid[Point { x: 0, y: 0 }], 'a');
        assert_eq!(grid[Point { x: 1, y: 1 }], 'd');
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
    fn set_updates_value_at_point() {
        let mut grid = Grid::new(
            Size {
                width: 2,
                height: 2,
            },
            vec![0, 1, 2, 3],
        );

        grid.set(Point { x: 1, y: 0 }, 99);

        assert_eq!(grid[Point { x: 1, y: 0 }], 99);
        assert_eq!(grid[Point { x: 0, y: 0 }], 0);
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
        assert!(grid.iter().all(|(_, &value)| value == 7));
    }

    #[test]
    fn map_transforms_all_values_and_preserves_size() {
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
        assert_eq!(doubled[Point { x: 0, y: 0 }], 2);
        assert_eq!(doubled[Point { x: 1, y: 1 }], 8);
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
        assert_eq!(flipped[Point { x: 0, y: 0 }], 3);
        assert_eq!(flipped[Point { x: 1, y: 0 }], 2);
        assert_eq!(flipped[Point { x: 2, y: 0 }], 1);
        assert_eq!(flipped[Point { x: 0, y: 1 }], 6);
        assert_eq!(flipped[Point { x: 1, y: 1 }], 5);
        assert_eq!(flipped[Point { x: 2, y: 1 }], 4);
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
        assert_eq!(rotated[Point { x: 0, y: 0 }], 4);
        assert_eq!(rotated[Point { x: 1, y: 0 }], 1);
        assert_eq!(rotated[Point { x: 0, y: 1 }], 5);
        assert_eq!(rotated[Point { x: 1, y: 1 }], 2);
        assert_eq!(rotated[Point { x: 0, y: 2 }], 6);
        assert_eq!(rotated[Point { x: 1, y: 2 }], 3);
    }

    #[test]
    fn rows_yields_each_row_in_order() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let rows: Vec<Vec<(Point, &i32)>> = grid.rows().map(|row| row.collect()).collect();

        assert_eq!(
            rows,
            vec![
                vec![
                    (Point { x: 0, y: 0 }, &1),
                    (Point { x: 1, y: 0 }, &2),
                    (Point { x: 2, y: 0 }, &3),
                ],
                vec![
                    (Point { x: 0, y: 1 }, &4),
                    (Point { x: 1, y: 1 }, &5),
                    (Point { x: 2, y: 1 }, &6),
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
    fn columns_yields_each_column_in_order() {
        let grid = Grid::new(
            Size {
                width: 3,
                height: 2,
            },
            vec![1, 2, 3, 4, 5, 6],
        );

        let columns: Vec<Vec<(Point, &i32)>> =
            grid.columns().map(|column| column.collect()).collect();

        assert_eq!(
            columns,
            vec![
                vec![(Point { x: 0, y: 0 }, &1), (Point { x: 0, y: 1 }, &4)],
                vec![(Point { x: 1, y: 0 }, &2), (Point { x: 1, y: 1 }, &5)],
                vec![(Point { x: 2, y: 0 }, &3), (Point { x: 2, y: 1 }, &6)],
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
