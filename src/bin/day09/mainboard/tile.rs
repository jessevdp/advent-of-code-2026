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
        match self {
            Obstruction => Blocked,
            Damaged => Unknown,
            _ if self.sides().is_some_and(|s| s.contains(&side)) => Required,
            _ => Blocked,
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

    pub fn sides(&self) -> Option<[Side; 2]> {
        match self {
            Vertical => Some([Top, Bottom]),
            Horizontal => Some([Left, Right]),
            BottomRight => Some([Bottom, Right]),
            BottomLeft => Some([Bottom, Left]),
            TopRight => Some([Top, Right]),
            TopLeft => Some([Top, Left]),
            Obstruction | Damaged => None,
        }
    }

    pub fn exit_side(&self, entry: Side) -> Option<Side> {
        let [a, b] = self.sides()?;
        if entry == a {
            Some(b)
        } else if entry == b {
            Some(a)
        } else {
            None
        }
    }

    pub fn from_edges(edges: Edges) -> Option<Self> {
        let possible_tiles = Self::possible(edges);
        if possible_tiles.len() == 1 {
            Some(possible_tiles[0])
        } else {
            None
        }
    }

    pub fn possible(edges: Edges) -> Vec<Self> {
        let constraints = [
            (Top, edges.top),
            (Bottom, edges.bottom),
            (Left, edges.left),
            (Right, edges.right),
        ];

        [
            Vertical,
            Horizontal,
            BottomRight,
            BottomLeft,
            TopRight,
            TopLeft,
        ]
        .into_iter()
        .filter(|tile| {
            constraints
                .iter()
                .all(|&(side, edge)| edge == Unknown || tile.edge(side) == edge)
        })
        .collect()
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

    #[test]
    fn sides_for_all_tiles() {
        let cases = [
            (Obstruction, None),
            (Damaged, None),
            (Vertical, Some([Top, Bottom])),
            (Horizontal, Some([Left, Right])),
            (BottomRight, Some([Bottom, Right])),
            (BottomLeft, Some([Bottom, Left])),
            (TopRight, Some([Top, Right])),
            (TopLeft, Some([Top, Left])),
        ];

        for (tile, expected) in cases {
            assert_eq!(tile.sides(), expected, "{tile:?}");
        }
    }

    #[test]
    fn exit_side_for_all_tiles() {
        let cases = [
            // (tile, top, bottom, left, right)
            (Obstruction, None, None, None, None),
            (Damaged, None, None, None, None),
            (Vertical, Some(Bottom), Some(Top), None, None),
            (Horizontal, None, None, Some(Right), Some(Left)),
            (BottomRight, None, Some(Right), None, Some(Bottom)),
            (BottomLeft, None, Some(Left), Some(Bottom), None),
            (TopRight, Some(Right), None, None, Some(Top)),
            (TopLeft, Some(Left), None, Some(Top), None),
        ];

        for (tile, top, bottom, left, right) in cases {
            assert_eq!(tile.exit_side(Top), top, "{tile:?} entering from Top");
            assert_eq!(
                tile.exit_side(Bottom),
                bottom,
                "{tile:?} entering from Bottom"
            );
            assert_eq!(tile.exit_side(Left), left, "{tile:?} entering from Left");
            assert_eq!(tile.exit_side(Right), right, "{tile:?} entering from Right");
        }
    }

    #[test]
    fn possible_filters_valid_traces() {
        let cases: &[(Edges, &[Tile])] = &[
            (
                Edges {
                    top: Unknown,
                    bottom: Unknown,
                    left: Unknown,
                    right: Unknown,
                },
                &[
                    Vertical,
                    Horizontal,
                    BottomRight,
                    BottomLeft,
                    TopRight,
                    TopLeft,
                ],
            ),
            (
                Edges {
                    top: Required,
                    bottom: Unknown,
                    left: Unknown,
                    right: Unknown,
                },
                &[Vertical, TopRight, TopLeft],
            ),
            (
                Edges {
                    top: Required,
                    bottom: Unknown,
                    left: Blocked,
                    right: Unknown,
                },
                &[Vertical, TopRight],
            ),
            (
                Edges {
                    top: Required,
                    bottom: Required,
                    left: Unknown,
                    right: Unknown,
                },
                &[Vertical],
            ),
            (
                Edges {
                    top: Blocked,
                    bottom: Unknown,
                    left: Blocked,
                    right: Unknown,
                },
                &[BottomRight],
            ),
            (
                Edges {
                    top: Required,
                    bottom: Required,
                    left: Required,
                    right: Unknown,
                },
                &[],
            ),
            (
                Edges {
                    top: Blocked,
                    bottom: Blocked,
                    left: Blocked,
                    right: Unknown,
                },
                &[],
            ),
        ];

        for &(edges, expected) in cases {
            let got = Tile::possible(edges);
            assert_eq!(got.len(), expected.len(), "{edges:?}: got {got:?}");
            for tile in expected {
                assert!(got.contains(tile), "{edges:?}: missing {tile:?} in {got:?}");
            }
        }
    }
}
