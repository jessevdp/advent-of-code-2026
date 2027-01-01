use std::hash::Hash;

use crate::pathfinding::{Path, Reached};

use super::super::astar;

pub struct WeightedWithHeuristic<N, S, H> {
    start: N,
    successors: S,
    heuristic: H,
}

impl<N, S, H> WeightedWithHeuristic<N, S, H> {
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
        IN: IntoIterator<Item = (N, usize)>,
        H: FnMut(&N) -> usize,
    {
        astar::find_goal(self.start, self.successors, self.heuristic, is_goal)
            .map(|(tree, goal)| tree.into_path(goal))
    }

    pub fn shortest_cost<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Reached<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = (N, usize)>,
        H: FnMut(&N) -> usize,
    {
        astar::find_goal(self.start, self.successors, self.heuristic, is_goal)
            .map(|(tree, goal)| tree.into_reached(goal))
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinding::test_graphs::{NonCloneNode, dead_end, non_clone_line, relax_seen};
    use crate::pathfinding::weighted;

    #[test]
    fn shortest_path_skips_off_path_nodes() {
        let mut expanded = 0;
        let successors = |&node: &isize| {
            expanded += 1;
            vec![(node - 1, 1), (node + 1, 1)]
        };

        let path = weighted(0_isize, successors)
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
            weighted('A', dead_end)
                .heuristic(|_| 0)
                .shortest_path(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_path_updates_when_cheaper_route_is_found() {
        let path = weighted('A', relax_seen)
            .heuristic(|&n| usize::from(n != 'D'))
            .shortest_path(|&n| n == 'D')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C', 'D']);
        assert_eq!(path.cost(), 4);
    }

    #[test]
    fn shortest_path_accepts_non_clone_nodes() {
        let path = weighted(NonCloneNode(0), non_clone_line)
            .heuristic(|n| (3 - n.0) * 2)
            .shortest_path(|n| n.0 == 3)
            .unwrap();

        let ids: Vec<usize> = path.iter().map(|n| n.0).collect();
        assert_eq!(ids, vec![0, 1, 2, 3]);
        assert_eq!(path.cost(), 6);
    }

    #[test]
    fn shortest_cost_skips_off_path_nodes() {
        let mut expanded = 0;
        let successors = |&node: &isize| {
            expanded += 1;
            vec![(node - 1, 1), (node + 1, 1)]
        };

        let reached = weighted(0_isize, successors)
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
            weighted('A', dead_end)
                .heuristic(|_| 0)
                .shortest_cost(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_cost_updates_when_cheaper_route_is_found() {
        let reached = weighted('A', relax_seen)
            .heuristic(|&n| usize::from(n != 'D'))
            .shortest_cost(|&n| n == 'D')
            .unwrap();

        assert_eq!(reached.node, 'D');
        assert_eq!(reached.cost, 4);
    }

    #[test]
    fn shortest_cost_accepts_non_clone_nodes() {
        let reached = weighted(NonCloneNode(0), non_clone_line)
            .heuristic(|n| (3 - n.0) * 2)
            .shortest_cost(|n| n.0 == 3)
            .unwrap();

        assert_eq!(reached.node, NonCloneNode(3));
        assert_eq!(reached.cost, 6);
    }
}
