use std::ops::Index;

use crate::geometry::{Point, Rect, Size};

use super::{Grid, GridView};

#[derive(Debug)]
pub struct GridSlice<'a, T> {
    pub(super) grid: &'a Grid<T>,
    pub(super) rect: Rect,
}

impl<T> GridView for GridSlice<'_, T> {
    type Item = T;

    fn size(&self) -> Size {
        self.rect.size()
    }

    fn get(&self, point: Point) -> Option<&T> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;

        if x >= self.width() || y >= self.height() {
            return None;
        }

        let origin = self.rect.origin();
        self.grid.get(Point {
            x: point.x + origin.x,
            y: point.y + origin.y,
        })
    }
}

impl<T> Index<Point> for GridSlice<'_, T> {
    type Output = T;

    fn index(&self, point: Point) -> &Self::Output {
        self.get(point)
            .unwrap_or_else(|| panic!("{point:?} out of bounds for {:?}", self.size()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_4x3_grid() -> Grid<i32> {
        Grid::new(
            Size {
                width: 4,
                height: 3,
            },
            vec![
                1, 2, 3, 4, //
                5, 6, 7, 8, //
                9, 10, 11, 12,
            ],
        )
    }

    #[test]
    fn slice_exposes_size_and_dimensions() {
        let grid = sample_4x3_grid();
        let slice = grid.slice(Rect::from_origin_and_size(
            Point { x: 1, y: 1 },
            Size {
                width: 3,
                height: 2,
            },
        ));

        assert_eq!(
            slice.size(),
            Size {
                width: 3,
                height: 2,
            }
        );
        assert_eq!(slice.width(), 3);
        assert_eq!(slice.height(), 2);
    }

    #[test]
    #[should_panic(expected = "must be non-negative")]
    fn slice_with_negative_origin_panics() {
        let grid = sample_4x3_grid();
        let rect = Rect::from_origin_and_size(
            Point { x: -1, y: 0 },
            Size {
                width: 2,
                height: 2,
            },
        );
        let _ = grid.slice(rect);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn slice_exceeding_grid_bounds_panics() {
        let grid = sample_4x3_grid();
        let rect = Rect::from_origin_and_size(
            Point { x: 2, y: 1 },
            Size {
                width: 3,
                height: 2,
            },
        );
        let _ = grid.slice(rect);
    }

    #[test]
    fn slice_get_uses_local_coordinates_and_bounds() {
        let grid = sample_4x3_grid();
        let slice = grid.slice(Rect::from_origin_and_size(
            Point { x: 1, y: 1 },
            Size {
                width: 2,
                height: 2,
            },
        ));

        assert_eq!(slice.get(Point { x: 0, y: 0 }), Some(&6));
        assert_eq!(slice.get(Point { x: 1, y: 0 }), Some(&7));
        assert_eq!(slice.get(Point { x: 0, y: 1 }), Some(&10));
        assert_eq!(slice.get(Point { x: 1, y: 1 }), Some(&11));
        assert_eq!(slice.get(Point { x: 2, y: 0 }), None);
        assert_eq!(slice.get(Point { x: 0, y: 2 }), None);
        assert_eq!(slice.get(Point { x: -1, y: 0 }), None);
    }

    #[test]
    fn slice_index_returns_value_at_local_point() {
        let grid = sample_4x3_grid();
        let slice = grid.slice(Rect::from_origin_and_size(
            Point { x: 1, y: 1 },
            Size {
                width: 2,
                height: 2,
            },
        ));

        assert_eq!(slice[Point { x: 0, y: 0 }], 6);
        assert_eq!(slice[Point { x: 1, y: 1 }], 11);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn slice_index_out_of_bounds_panics() {
        let grid = sample_4x3_grid();
        let slice = grid.slice(Rect::from_origin_and_size(
            Point { x: 1, y: 1 },
            Size {
                width: 2,
                height: 2,
            },
        ));

        let _ = slice[Point { x: 2, y: 0 }];
    }

    #[test]
    fn slice_supports_grid_view_helpers() {
        let grid = sample_4x3_grid();
        let slice = grid.slice(Rect::from_origin_and_size(
            Point { x: 1, y: 1 },
            Size {
                width: 2,
                height: 2,
            },
        ));

        let rows: Vec<Vec<(Point, &i32)>> = slice.rows().map(|row| row.collect()).collect();
        assert_eq!(
            rows,
            vec![
                vec![(Point { x: 0, y: 0 }, &6), (Point { x: 1, y: 0 }, &7)],
                vec![(Point { x: 0, y: 1 }, &10), (Point { x: 1, y: 1 }, &11)],
            ]
        );

        let owned = slice.to_grid();
        assert_eq!(
            owned.size(),
            Size {
                width: 2,
                height: 2,
            }
        );
        assert_eq!(owned[Point { x: 0, y: 0 }], 6);
        assert_eq!(owned[Point { x: 1, y: 1 }], 11);
    }
}
