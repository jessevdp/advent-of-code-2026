use std::hash::Hash;

use crate::pathfinding::{Path, Reached};

use super::super::astar;
use super::WeightedWithHeuristic;

pub struct Weighted<N, S> {
    start: N,
    successors: S,
}

impl<N, S> Weighted<N, S> {
    pub(in crate::pathfinding::weighted) fn new(start: N, successors: S) -> Self {
        Self { start, successors }
    }

    pub fn heuristic<H>(self, heuristic: H) -> WeightedWithHeuristic<N, S, H>
    where
        H: FnMut(&N) -> usize,
    {
        WeightedWithHeuristic::new(self.start, self.successors, heuristic)
    }

    pub fn reachable<IN>(self) -> impl Iterator<Item = Path<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = (N, usize)>,
    {
        astar::iter_paths(self.start, self.successors, |_| 0)
    }

    pub fn reachable_costs<IN>(self) -> impl Iterator<Item = Reached<N>>
    where
        N: Eq + Hash + Clone,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = (N, usize)>,
    {
        astar::iter_costs(self.start, self.successors)
    }

    pub fn shortest_path<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Path<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = (N, usize)>,
    {
        self.heuristic(|_| 0).shortest_path(is_goal)
    }

    pub fn shortest_cost<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Reached<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = (N, usize)>,
    {
        self.heuristic(|_| 0).shortest_cost(is_goal)
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinding::test_graphs::{
        NonCloneNode, cycle, dead_end, empty, infinite_line, multi_goal, non_clone_line,
        relax_seen, shortcut, zero_cost_edges,
    };
    use crate::pathfinding::weighted;

    #[test]
    fn reachable_yields_start_first_with_zero_cost() {
        let mut iter = weighted('A', empty).reachable();

        let first = iter.next().unwrap();
        assert_eq!(first.end(), &'A');
        assert_eq!(first.cost(), 0);
        assert_eq!(first.to_vec(), vec!['A']);
        assert!(iter.next().is_none());
    }

    #[test]
    fn reachable_yields_nodes_in_shortest_cost_order() {
        let results: Vec<(char, usize)> = weighted('A', shortcut)
            .reachable()
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 3), ('C', 7)]);
    }

    #[test]
    fn reachable_visits_each_node_once_in_cycle() {
        let results: Vec<(char, usize)> = weighted('A', cycle)
            .reachable()
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 1), ('C', 3)]);
    }

    #[test]
    fn reachable_follows_zero_cost_edges() {
        let results: Vec<(char, usize)> = weighted('A', zero_cost_edges)
            .reachable()
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 0), ('C', 0), ('D', 2)]);
    }

    #[test]
    fn reachable_stops_lazily_on_infinite_graph() {
        let results: Vec<(usize, usize)> = weighted(0_usize, infinite_line)
            .reachable()
            .take_while(|path| path.cost() <= 3)
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }

    #[test]
    fn shortest_path_returns_zero_cost_when_start_is_goal() {
        let path = weighted('A', empty).shortest_path(|&n| n == 'A').unwrap();

        assert_eq!(path.to_vec(), vec!['A']);
        assert_eq!(path.cost(), 0);
    }

    #[test]
    fn shortest_path_finds_cheapest_weighted_path() {
        let path = weighted('A', shortcut)
            .shortest_path(|&n| n == 'C')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C']);
        assert_eq!(path.cost(), 7);
    }

    #[test]
    fn shortest_path_returns_none_when_unreachable() {
        assert!(
            weighted('A', dead_end)
                .shortest_path(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_path_updates_when_cheaper_route_to_seen_node_is_found() {
        let path = weighted('A', relax_seen)
            .shortest_path(|&n| n == 'D')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C', 'D']);
        assert_eq!(path.cost(), 4);
    }

    #[test]
    fn shortest_path_stops_at_nearest_goal() {
        let path = weighted('A', multi_goal)
            .shortest_path(|&n| n == 'B' || n == 'D')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'C', 'D']);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn shortest_path_prefers_zero_cost_detour() {
        let path = weighted('A', zero_cost_edges)
            .shortest_path(|&n| n == 'D')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C', 'D']);
        assert_eq!(path.cost(), 2);
    }

    #[test]
    fn shortest_path_accepts_non_clone_nodes() {
        let path = weighted(NonCloneNode(0), non_clone_line)
            .shortest_path(|n| n.0 == 3)
            .unwrap();

        let ids: Vec<usize> = path.iter().map(|n| n.0).collect();
        assert_eq!(ids, vec![0, 1, 2, 3]);
        assert_eq!(path.cost(), 6);
    }

    #[test]
    fn reachable_costs_yields_start_first_with_zero_cost() {
        let mut iter = weighted('A', empty).reachable_costs();

        let first = iter.next().unwrap();
        assert_eq!(first.node, 'A');
        assert_eq!(first.cost, 0);
        assert!(iter.next().is_none());
    }

    #[test]
    fn reachable_costs_yields_nodes_in_shortest_cost_order() {
        let results: Vec<(char, usize)> = weighted('A', shortcut)
            .reachable_costs()
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 3), ('C', 7)]);
    }

    #[test]
    fn reachable_costs_visits_each_node_once_in_cycle() {
        let results: Vec<(char, usize)> = weighted('A', cycle)
            .reachable_costs()
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 1), ('C', 3)]);
    }

    #[test]
    fn reachable_costs_follows_zero_cost_edges() {
        let results: Vec<(char, usize)> = weighted('A', zero_cost_edges)
            .reachable_costs()
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 0), ('C', 0), ('D', 2)]);
    }

    #[test]
    fn reachable_costs_stops_lazily_on_infinite_graph() {
        let results: Vec<(usize, usize)> = weighted(0_usize, infinite_line)
            .reachable_costs()
            .take_while(|r| r.cost <= 3)
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }

    #[test]
    fn shortest_cost_returns_zero_when_start_is_goal() {
        let reached = weighted('A', empty).shortest_cost(|&n| n == 'A').unwrap();

        assert_eq!(reached.node, 'A');
        assert_eq!(reached.cost, 0);
    }

    #[test]
    fn shortest_cost_finds_cheapest_weighted_cost() {
        let reached = weighted('A', shortcut)
            .shortest_cost(|&n| n == 'C')
            .unwrap();

        assert_eq!(reached.node, 'C');
        assert_eq!(reached.cost, 7);
    }

    #[test]
    fn shortest_cost_returns_none_when_unreachable() {
        assert!(
            weighted('A', dead_end)
                .shortest_cost(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_cost_updates_when_cheaper_route_to_seen_node_is_found() {
        let reached = weighted('A', relax_seen)
            .shortest_cost(|&n| n == 'D')
            .unwrap();

        assert_eq!(reached.node, 'D');
        assert_eq!(reached.cost, 4);
    }

    #[test]
    fn shortest_cost_stops_at_nearest_goal() {
        let reached = weighted('A', multi_goal)
            .shortest_cost(|&n| n == 'B' || n == 'D')
            .unwrap();

        assert_eq!(reached.node, 'D');
        assert_eq!(reached.cost, 3);
    }

    #[test]
    fn shortest_cost_prefers_zero_cost_detour() {
        let reached = weighted('A', zero_cost_edges)
            .shortest_cost(|&n| n == 'D')
            .unwrap();

        assert_eq!(reached.node, 'D');
        assert_eq!(reached.cost, 2);
    }

    #[test]
    fn shortest_cost_accepts_non_clone_nodes() {
        let reached = weighted(NonCloneNode(0), non_clone_line)
            .shortest_cost(|n| n.0 == 3)
            .unwrap();

        assert_eq!(reached.node, NonCloneNode(3));
        assert_eq!(reached.cost, 6);
    }
}
