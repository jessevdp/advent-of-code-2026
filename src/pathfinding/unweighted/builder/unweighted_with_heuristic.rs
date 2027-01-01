use std::hash::Hash;

use crate::pathfinding::{Path, Reached};

use super::super::astar;

pub struct UnweightedWithHeuristic<N, S, H> {
    start: N,
    successors: S,
    heuristic: H,
}

impl<N, S, H> UnweightedWithHeuristic<N, S, H> {
    pub(super) fn new(start: N, successors: S, heuristic: H) -> Self {
        Self {
            start,
            successors,
            heuristic,
        }
    }

    pub fn shortest_path<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Path<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
        H: FnMut(&N) -> usize,
    {
        astar::find_goal(self.start, self.successors, self.heuristic, is_goal)
            .map(|(tree, goal)| tree.into_path(goal))
    }

    pub fn shortest_cost<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Reached<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
        H: FnMut(&N) -> usize,
    {
        astar::find_goal(self.start, self.successors, self.heuristic, is_goal)
            .map(|(tree, goal)| tree.into_reached(goal))
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinding::test_graphs::NonCloneNode;
    use crate::pathfinding::unweighted;

    fn dead_end(node: &char) -> Vec<char> {
        match node {
            'A' => vec!['B'],
            _ => vec![],
        }
    }

    fn two_paths(node: &char) -> Vec<char> {
        match node {
            'A' => vec!['B', 'C'],
            'B' => vec!['D'],
            'C' => vec!['E'],
            'D' => vec!['E'],
            'E' => vec!['F'],
            _ => vec![],
        }
    }

    fn non_clone_line(node: &NonCloneNode) -> Vec<NonCloneNode> {
        if node.0 < 3 {
            vec![NonCloneNode(node.0 + 1)]
        } else {
            vec![]
        }
    }

    #[test]
    fn shortest_path_skips_off_path_nodes() {
        let mut expanded = 0;
        let successors = |&node: &isize| {
            expanded += 1;
            vec![node - 1, node + 1]
        };

        let path = unweighted(0_isize, successors)
            .heuristic(|&n| (5 - n).unsigned_abs())
            .shortest_path(|&n| n == 5)
            .unwrap();

        assert_eq!(path.to_vec(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(path.cost(), 5);
        assert_eq!(expanded, 5);
    }

    #[test]
    fn shortest_path_returns_none_when_unreachable() {
        assert!(
            unweighted('A', dead_end)
                .heuristic(|_| 0)
                .shortest_path(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_path_updates_when_shorter_route_is_found_with_inconsistent_heuristic() {
        let path = unweighted('A', two_paths)
            .heuristic(|&n| match n {
                'B' => 0,
                'C' => 2,
                'D' => 0,
                'E' => 1,
                _ => 0,
            })
            .shortest_path(|&n| n == 'F')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'C', 'E', 'F']);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn shortest_path_accepts_non_clone_nodes() {
        let path = unweighted(NonCloneNode(0), non_clone_line)
            .heuristic(|n| 3 - n.0)
            .shortest_path(|n| n.0 == 3)
            .unwrap();

        let ids: Vec<usize> = path.iter().map(|n| n.0).collect();
        assert_eq!(ids, vec![0, 1, 2, 3]);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn shortest_cost_skips_off_path_nodes() {
        let mut expanded = 0;
        let successors = |&node: &isize| {
            expanded += 1;
            vec![node - 1, node + 1]
        };

        let reached = unweighted(0_isize, successors)
            .heuristic(|&n| (5 - n).unsigned_abs())
            .shortest_cost(|&n| n == 5)
            .unwrap();

        assert_eq!(reached.node, 5);
        assert_eq!(reached.cost, 5);
        assert_eq!(expanded, 5);
    }

    #[test]
    fn shortest_cost_returns_none_when_unreachable() {
        assert!(
            unweighted('A', dead_end)
                .heuristic(|_| 0)
                .shortest_cost(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_cost_updates_when_shorter_route_is_found_with_inconsistent_heuristic() {
        let reached = unweighted('A', two_paths)
            .heuristic(|&n| match n {
                'B' => 0,
                'C' => 2,
                'D' => 0,
                'E' => 1,
                _ => 0,
            })
            .shortest_cost(|&n| n == 'F')
            .unwrap();

        assert_eq!(reached.node, 'F');
        assert_eq!(reached.cost, 3);
    }

    #[test]
    fn shortest_cost_accepts_non_clone_nodes() {
        let reached = unweighted(NonCloneNode(0), non_clone_line)
            .heuristic(|n| 3 - n.0)
            .shortest_cost(|n| n.0 == 3)
            .unwrap();

        assert_eq!(reached.node, NonCloneNode(3));
        assert_eq!(reached.cost, 3);
    }
}
