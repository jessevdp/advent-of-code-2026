use super::edge::{Edge, Edges};
use super::side::Side;

use Edge::*;
use Side::*;
use Tile::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl Tile {
    pub fn parse(c: char) -> Self {
        match c {
            '#' => Obstruction,
            '.' => Damaged,
            '|' => Vertical,
            '-' => Horizontal,
            'F' => BottomRight,
            '7' => BottomLeft,
            'L' => TopRight,
            'J' => TopLeft,
            _ => panic!("unknown tile {c:?}"),
        }
    }

    pub fn edge(&self, side: Side) -> Edge {
        match (self, side) {
            (Obstruction, _) => Blocked,
            (Damaged, _) => Unknown,
            (Vertical, Bottom | Top) => Required,
            (Horizontal, Left | Right) => Required,
            (BottomRight, Bottom | Right) => Required,
            (BottomLeft, Bottom | Left) => Required,
            (TopRight, Top | Right) => Required,
            (TopLeft, Top | Left) => Required,
            _ => Blocked,
        }
    }

    pub fn from_edges(edges: Edges) -> Option<Self> {
        match (edges.top, edges.bottom, edges.left, edges.right) {
            (Required, Required, _, _) => Some(Vertical),
            (_, _, Blocked, Blocked) => Some(Vertical),

            (_, _, Required, Required) => Some(Horizontal),
            (Blocked, Blocked, _, _) => Some(Horizontal),

            (_, Required, Required, _) => Some(BottomLeft),
            (Blocked, _, _, Blocked) => Some(BottomLeft),

            (Required, _, _, Required) => Some(TopRight),
            (_, Blocked, Blocked, _) => Some(TopRight),

            (Required, _, Required, _) => Some(TopLeft),
            (_, Blocked, _, Blocked) => Some(TopLeft),

            (_, Required, _, Required) => Some(BottomRight),
            (Blocked, _, Blocked, _) => Some(BottomRight),

            _ => None,
        }
    }

    pub fn print_time(&self) -> usize {
        match self {
            Obstruction => 0,
            Damaged => 0,
            Vertical => 2,
            Horizontal => 3,
            BottomRight => 5,
            BottomLeft => 7,
            TopRight => 11,
            TopLeft => 13,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_all_tiles() {
        let cases = [
            ('#', Obstruction),
            ('.', Damaged),
            ('|', Vertical),
            ('-', Horizontal),
            ('F', BottomRight),
            ('7', BottomLeft),
            ('L', TopRight),
            ('J', TopLeft),
        ];

        for (ch, expected) in cases {
            assert_eq!(Tile::parse(ch), expected, "parsing {ch:?}");
        }
    }

    #[test]
    #[should_panic(expected = "unknown tile '?'")]
    fn parse_unknown_tile_panics() {
        Tile::parse('?');
    }

    #[test]
    fn edge_for_all_tiles_and_sides() {
        let cases = [
            // (tile, top, bottom, left, right)
            (Obstruction, Blocked, Blocked, Blocked, Blocked),
            (Damaged, Unknown, Unknown, Unknown, Unknown),
            (Vertical, Required, Required, Blocked, Blocked),
            (Horizontal, Blocked, Blocked, Required, Required),
            (BottomRight, Blocked, Required, Blocked, Required),
            (BottomLeft, Blocked, Required, Required, Blocked),
            (TopRight, Required, Blocked, Blocked, Required),
            (TopLeft, Required, Blocked, Required, Blocked),
        ];

        for (tile, top, bottom, left, right) in cases {
            assert_eq!(tile.edge(Top), top, "{tile:?} top");
            assert_eq!(tile.edge(Bottom), bottom, "{tile:?} bottom");
            assert_eq!(tile.edge(Left), left, "{tile:?} left");
            assert_eq!(tile.edge(Right), right, "{tile:?} right");
        }
    }

    #[test]
    fn from_edges_with_two_required() {
        let cases = [
            (
                Edges {
                    top: Required,
                    bottom: Required,
                    left: Unknown,
                    right: Unknown,
                },
                Some(Vertical),
            ),
            (
                Edges {
                    top: Unknown,
                    bottom: Unknown,
                    left: Required,
                    right: Required,
                },
                Some(Horizontal),
            ),
            (
                Edges {
                    top: Unknown,
                    bottom: Required,
                    left: Unknown,
                    right: Required,
                },
                Some(BottomRight),
            ),
            (
                Edges {
                    top: Unknown,
                    bottom: Required,
                    left: Required,
                    right: Unknown,
                },
                Some(BottomLeft),
            ),
            (
                Edges {
                    top: Required,
                    bottom: Unknown,
                    left: Unknown,
                    right: Required,
                },
                Some(TopRight),
            ),
            (
                Edges {
                    top: Required,
                    bottom: Unknown,
                    left: Required,
                    right: Unknown,
                },
                Some(TopLeft),
            ),
        ];

        for (edges, expected) in cases {
            assert_eq!(Tile::from_edges(edges), expected, "{edges:?}");
        }
    }

    #[test]
    fn from_edges_with_two_blocked() {
        let cases = [
            (
                Edges {
                    top: Unknown,
                    bottom: Unknown,
                    left: Blocked,
                    right: Blocked,
                },
                Some(Vertical),
            ),
            (
                Edges {
                    top: Blocked,
                    bottom: Blocked,
                    left: Unknown,
                    right: Unknown,
                },
                Some(Horizontal),
            ),
            (
                Edges {
                    top: Blocked,
                    bottom: Unknown,
                    left: Blocked,
                    right: Unknown,
                },
                Some(BottomRight),
            ),
            (
                Edges {
                    top: Blocked,
                    bottom: Unknown,
                    left: Unknown,
                    right: Blocked,
                },
                Some(BottomLeft),
            ),
            (
                Edges {
                    top: Unknown,
                    bottom: Blocked,
                    left: Blocked,
                    right: Unknown,
                },
                Some(TopRight),
            ),
            (
                Edges {
                    top: Unknown,
                    bottom: Blocked,
                    left: Unknown,
                    right: Blocked,
                },
                Some(TopLeft),
            ),
        ];

        for (edges, expected) in cases {
            assert_eq!(Tile::from_edges(edges), expected, "{edges:?}");
        }
    }

    #[test]
    fn from_edges_ambiguous_returns_none() {
        let cases = [
            Edges {
                top: Unknown,
                bottom: Unknown,
                left: Unknown,
                right: Unknown,
            },
            Edges {
                top: Required,
                bottom: Unknown,
                left: Unknown,
                right: Unknown,
            },
            Edges {
                top: Blocked,
                bottom: Unknown,
                left: Unknown,
                right: Unknown,
            },
            Edges {
                top: Required,
                bottom: Blocked,
                left: Unknown,
                right: Unknown,
            },
            Edges {
                top: Required,
                bottom: Unknown,
                left: Blocked,
                right: Unknown,
            },
            Edges {
                top: Unknown,
                bottom: Required,
                left: Unknown,
                right: Blocked,
            },
            Edges {
                top: Blocked,
                bottom: Unknown,
                left: Required,
                right: Unknown,
            },
        ];

        for edges in cases {
            assert_eq!(Tile::from_edges(edges), None, "{edges:?}");
        }
    }

    #[test]
    fn print_time_for_all_tiles() {
        let cases = [
            (Obstruction, 0),
            (Damaged, 0),
            (Vertical, 2),
            (Horizontal, 3),
            (BottomRight, 5),
            (BottomLeft, 7),
            (TopRight, 11),
            (TopLeft, 13),
        ];

        for (tile, expected) in cases {
            assert_eq!(tile.print_time(), expected, "{tile:?}");
        }
    }
}
