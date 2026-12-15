use std::hash::Hash;

use super::search;

use super::Path;

pub fn reachable<N, IN>(start: N, successors: impl FnMut(&N) -> IN) -> impl Iterator<Item = Path<N>>
where
    N: Eq + Hash + Clone,
    IN: IntoIterator<Item = (N, usize)>,
{
    search(start, successors, |_node| 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable_yields_nodes_in_shortest_cost_order() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 3), ('C', 10)],
            'B' => vec![('C', 4)],
            _ => vec![],
        };

        let results: Vec<(char, usize)> = reachable('A', successors)
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 3), ('C', 7)]);
    }

    #[test]
    fn reachable_handles_cycles() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 1)],
            'B' => vec![('A', 1), ('C', 2)],
            _ => vec![],
        };

        let results: Vec<(char, usize)> = reachable('A', successors)
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![('A', 0), ('B', 1), ('C', 3)]);
    }

    #[test]
    fn reachable_stops_lazily_on_infinite_graph() {
        let results: Vec<(usize, usize)> = reachable(0_usize, |&n| vec![(n + 1, 1)])
            .take_while(|path| path.cost() <= 3)
            .map(|path| (*path.end(), path.cost()))
            .collect();

        assert_eq!(results, vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
    }
}
