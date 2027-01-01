use std::hash::Hash;

use crate::pathfinding::{Path, Reached};

use super::super::bfs;
use super::UnweightedWithHeuristic;

pub struct Unweighted<N, S> {
    start: N,
    successors: S,
}

impl<N, S> Unweighted<N, S> {
    pub(in crate::pathfinding::unweighted) fn new(start: N, successors: S) -> Self {
        Self { start, successors }
    }

    pub fn heuristic<H>(self, heuristic: H) -> UnweightedWithHeuristic<N, S, H>
    where
        H: FnMut(&N) -> usize,
    {
        UnweightedWithHeuristic::new(self.start, self.successors, heuristic)
    }

    pub fn reachable<IN>(self) -> impl Iterator<Item = Path<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
    {
        bfs::iter_paths(self.start, self.successors)
    }

    pub fn reachable_costs<IN>(self) -> impl Iterator<Item = Reached<N>>
    where
        N: Eq + Hash + Clone,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
    {
        bfs::iter_costs(self.start, self.successors)
    }

    pub fn shortest_path<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Path<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
    {
        bfs::find_goal(self.start, self.successors, is_goal)
            .map(|(tree, goal)| tree.into_path(goal))
    }

    pub fn shortest_cost<IN>(self, is_goal: impl FnMut(&N) -> bool) -> Option<Reached<N>>
    where
        N: Eq + Hash,
        S: FnMut(&N) -> IN,
        IN: IntoIterator<Item = N>,
    {
        bfs::find_goal(self.start, self.successors, is_goal)
            .map(|(tree, goal)| tree.into_reached(goal))
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinding::test_graphs::NonCloneNode;
    use crate::pathfinding::unweighted;

    fn empty(_: &char) -> Vec<char> {
        vec![]
    }

    fn branching(node: &char) -> Vec<char> {
        match node {
            'A' => vec!['B', 'C'],
            'B' => vec!['D'],
            'C' => vec!['E'],
            'D' => vec!['E'],
            _ => vec![],
        }
    }

    fn cycle(node: &char) -> Vec<char> {
        match node {
            'A' => vec!['B'],
            'B' => vec!['A', 'C'],
            _ => vec![],
        }
    }

    fn infinite_line(&n: &usize) -> Vec<usize> {
        vec![n + 1]
    }

    fn dead_end(node: &char) -> Vec<char> {
        match node {
            'A' => vec!['B'],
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
    fn reachable_yields_start_first_with_zero_cost() {
        let mut iter = unweighted('A', empty).reachable();

        let first = iter.next().unwrap();
        assert_eq!(first.to_vec(), vec!['A']);
        assert_eq!(first.cost(), 0);
        assert!(iter.next().is_none());
    }

    #[test]
    fn reachable_yields_nodes_in_breadth_first_order() {
        let results: Vec<(char, usize)> = unweighted('A', branching)
            .reachable()
            .map(|p| (*p.end(), p.cost()))
            .collect();

        assert_eq!(
            results,
            vec![('A', 0), ('B', 1), ('C', 1), ('D', 2), ('E', 2)]
        );
    }

    #[test]
    fn reachable_visits_each_node_once_in_cycle() {
        let results: Vec<(char, usize)> = unweighted('A', cycle)
            .reachable()
            .map(|p| (*p.end(), p.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 1), ('C', 2)]);
    }

    #[test]
    fn reachable_stops_lazily_on_infinite_graph() {
        let results: Vec<(usize, usize)> = unweighted(0_usize, infinite_line)
            .reachable()
            .take_while(|p| p.cost() <= 3)
            .map(|p| (*p.end(), p.cost()))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }

    #[test]
    fn reachable_accepts_non_clone_nodes() {
        let results: Vec<(usize, usize)> = unweighted(NonCloneNode(0), non_clone_line)
            .reachable()
            .map(|p| (p.end().0, p.cost()))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }

    #[test]
    fn reachable_costs_yields_start_first_with_zero_cost() {
        let mut iter = unweighted('A', empty).reachable_costs();

        let first = iter.next().unwrap();
        assert_eq!(first.node, 'A');
        assert_eq!(first.cost, 0);
        assert!(iter.next().is_none());
    }

    #[test]
    fn reachable_costs_yields_nodes_in_breadth_first_order() {
        let results: Vec<(char, usize)> = unweighted('A', branching)
            .reachable_costs()
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(
            results,
            vec![('A', 0), ('B', 1), ('C', 1), ('D', 2), ('E', 2)]
        );
    }

    #[test]
    fn reachable_costs_visits_each_node_once_in_cycle() {
        let results: Vec<(char, usize)> = unweighted('A', cycle)
            .reachable_costs()
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 1), ('C', 2)]);
    }

    #[test]
    fn reachable_costs_stops_lazily_on_infinite_graph() {
        let results: Vec<(usize, usize)> = unweighted(0_usize, infinite_line)
            .reachable_costs()
            .take_while(|r| r.cost <= 3)
            .map(|r| (r.node, r.cost))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }

    #[test]
    fn shortest_path_returns_single_node_when_start_is_goal() {
        let path = unweighted('A', empty).shortest_path(|&n| n == 'A').unwrap();

        assert_eq!(path.to_vec(), vec!['A']);
        assert_eq!(path.cost(), 0);
    }

    #[test]
    fn shortest_path_finds_fewest_hops() {
        let path = unweighted('A', branching)
            .shortest_path(|&n| n == 'E')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'C', 'E']);
        assert_eq!(path.cost(), 2);
    }

    #[test]
    fn shortest_path_returns_none_when_unreachable() {
        assert!(
            unweighted('A', dead_end)
                .shortest_path(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_path_stops_at_nearest_goal() {
        let path = unweighted('A', branching)
            .shortest_path(|&n| n == 'C' || n == 'D')
            .unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'C']);
        assert_eq!(path.cost(), 1);
    }

    #[test]
    fn shortest_path_accepts_non_clone_nodes() {
        let path = unweighted(NonCloneNode(0), non_clone_line)
            .shortest_path(|n| n.0 == 3)
            .unwrap();

        let ids: Vec<usize> = path.iter().map(|n| n.0).collect();
        assert_eq!(ids, vec![0, 1, 2, 3]);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn shortest_cost_returns_zero_when_start_is_goal() {
        let reached = unweighted('A', empty).shortest_cost(|&n| n == 'A').unwrap();

        assert_eq!(reached.node, 'A');
        assert_eq!(reached.cost, 0);
    }

    #[test]
    fn shortest_cost_finds_fewest_hops() {
        let reached = unweighted('A', branching)
            .shortest_cost(|&n| n == 'E')
            .unwrap();

        assert_eq!(reached.node, 'E');
        assert_eq!(reached.cost, 2);
    }

    #[test]
    fn shortest_cost_returns_none_when_unreachable() {
        assert!(
            unweighted('A', dead_end)
                .shortest_cost(|&n| n == 'Z')
                .is_none()
        );
    }

    #[test]
    fn shortest_cost_stops_at_nearest_goal() {
        let reached = unweighted('A', branching)
            .shortest_cost(|&n| n == 'C' || n == 'D')
            .unwrap();

        assert_eq!(reached.node, 'C');
        assert_eq!(reached.cost, 1);
    }

    #[test]
    fn shortest_cost_accepts_non_clone_nodes() {
        let reached = unweighted(NonCloneNode(0), non_clone_line)
            .shortest_cost(|n| n.0 == 3)
            .unwrap();

        assert_eq!(reached.node, NonCloneNode(3));
        assert_eq!(reached.cost, 3);
    }
}
