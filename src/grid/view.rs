use crate::geometry::{Point, Size};

use super::Grid;

pub trait GridView {
    type Item;

    fn size(&self) -> Size;
    fn get(&self, point: Point) -> Option<&Self::Item>;

    fn width(&self) -> usize {
        self.size().width
    }

    fn height(&self) -> usize {
        self.size().height
    }

    fn iter(&self) -> impl Iterator<Item = (Point, &Self::Item)> {
        (0..self.height()).flat_map(move |y| {
            (0..self.width()).map(move |x| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, self.get(point).unwrap())
            })
        })
    }

    fn rows(&self) -> impl Iterator<Item = impl Iterator<Item = (Point, &Self::Item)>> {
        (0..self.height()).map(move |y| {
            (0..self.width()).map(move |x| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, self.get(point).unwrap())
            })
        })
    }

    fn columns(&self) -> impl Iterator<Item = impl Iterator<Item = (Point, &Self::Item)>> {
        (0..self.width()).map(move |x| {
            (0..self.height()).map(move |y| {
                let point = Point {
                    x: x as isize,
                    y: y as isize,
                };
                (point, self.get(point).unwrap())
            })
        })
    }

    fn to_grid(&self) -> Grid<Self::Item>
    where
        Self::Item: Clone,
    {
        let values = self.iter().map(|(_, value)| value.clone()).collect();
        Grid::new(self.size(), values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestView<T> {
        size: Size,
        values: Vec<T>,
    }

    impl<T> GridView for TestView<T> {
        type Item = T;

        fn size(&self) -> Size {
            self.size
        }

        fn get(&self, point: Point) -> Option<&T> {
            let x = usize::try_from(point.x).ok()?;
            let y = usize::try_from(point.y).ok()?;
            if x < self.size.width && y < self.size.height {
                Some(&self.values[self.size.width * y + x])
            } else {
                None
            }
        }
    }

    #[test]
    fn width_and_height_return_dimensions() {
        let view = TestView {
            size: Size {
                width: 2,
                height: 3,
            },
            values: vec![0; 6],
        };

        assert_eq!(view.width(), 2);
        assert_eq!(view.height(), 3);
    }

    #[test]
    fn iter_yields_all_points_and_values_in_order() {
        let view = TestView {
            size: Size {
                width: 2,
                height: 2,
            },
            values: vec![0, 1, 2, 3],
        };

        let entries: Vec<(Point, &i32)> = view.iter().collect();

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
    fn rows_yields_each_row_in_order() {
        let view = TestView {
            size: Size {
                width: 3,
                height: 2,
            },
            values: vec![1, 2, 3, 4, 5, 6],
        };

        let rows: Vec<Vec<(Point, &i32)>> = view.rows().map(|row| row.collect()).collect();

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
    fn rows_on_empty_view_is_empty() {
        let view: TestView<i32> = TestView {
            size: Size {
                width: 0,
                height: 0,
            },
            values: vec![],
        };

        assert_eq!(view.rows().count(), 0);
    }

    #[test]
    fn columns_yields_each_column_in_order() {
        let view = TestView {
            size: Size {
                width: 3,
                height: 2,
            },
            values: vec![1, 2, 3, 4, 5, 6],
        };

        let columns: Vec<Vec<(Point, &i32)>> =
            view.columns().map(|column| column.collect()).collect();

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
    fn columns_on_empty_view_is_empty() {
        let view: TestView<i32> = TestView {
            size: Size {
                width: 0,
                height: 0,
            },
            values: vec![],
        };

        assert_eq!(view.columns().count(), 0);
    }

    #[test]
    fn to_grid_builds_owned_grid() {
        let view = TestView {
            size: Size {
                width: 3,
                height: 2,
            },
            values: vec![1, 2, 3, 4, 5, 6],
        };

        let owned = view.to_grid();

        assert_eq!(
            owned.size(),
            Size {
                width: 3,
                height: 2,
            }
        );
        assert_eq!(owned[Point { x: 0, y: 0 }], 1);
        assert_eq!(owned[Point { x: 2, y: 1 }], 6);
    }
}
