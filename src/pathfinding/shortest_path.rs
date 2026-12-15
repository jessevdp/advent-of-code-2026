use std::hash::Hash;

use super::search;

use super::Path;

pub fn shortest_path<N, IN>(
    start: N,
    successors: impl FnMut(&N) -> IN,
    is_goal: impl FnMut(&N) -> bool,
) -> Option<Path<N>>
where
    N: Eq + Hash + Clone,
    IN: IntoIterator<Item = (N, usize)>,
{
    shortest_path_with_heuristic(start, successors, |_node| 0, is_goal)
}

pub fn shortest_path_with_heuristic<N, IN>(
    start: N,
    successors: impl FnMut(&N) -> IN,
    heuristic: impl FnMut(&N) -> usize,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<Path<N>>
where
    N: Eq + Hash + Clone,
    IN: IntoIterator<Item = (N, usize)>,
{
    search(start, successors, heuristic).find(|path| is_goal(path.end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_path_returns_zero_cost_when_start_is_goal() {
        let path = shortest_path('A', |_| Vec::<(char, usize)>::new(), |&n| n == 'A').unwrap();

        assert_eq!(path.to_vec(), vec!['A']);
        assert_eq!(path.cost(), 0);
    }

    #[test]
    fn shortest_path_finds_cheapest_weighted_path() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 3), ('C', 10)],
            'B' => vec![('C', 4)],
            _ => vec![],
        };

        let path = shortest_path('A', successors, |&n| n == 'C').unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C']);
        assert_eq!(path.cost(), 7);
    }

    #[test]
    fn shortest_path_returns_none_when_unreachable() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 1)],
            _ => vec![],
        };

        assert!(shortest_path('A', successors, |&n| n == 'Z').is_none());
    }

    #[test]
    fn shortest_path_updates_when_cheaper_route_to_seen_node_is_found() {
        let successors = |&node: &char| match node {
            'A' => vec![('C', 10), ('B', 1)],
            'B' => vec![('C', 2)],
            'C' => vec![('D', 1)],
            _ => vec![],
        };

        let path = shortest_path('A', successors, |&n| n == 'D').unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'B', 'C', 'D']);
        assert_eq!(path.cost(), 4);
    }

    #[test]
    fn shortest_path_stops_at_nearest_goal() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 5), ('C', 2)],
            'C' => vec![('D', 1)],
            _ => vec![],
        };

        let path = shortest_path('A', successors, |&n| n == 'B' || n == 'D').unwrap();

        assert_eq!(path.to_vec(), vec!['A', 'C', 'D']);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn shortest_path_with_heuristic_skips_off_path_nodes() {
        let mut expanded = 0;
        let successors = |&node: &isize| {
            expanded += 1;
            vec![(node - 1, 1), (node + 1, 1)]
        };

        let path = shortest_path_with_heuristic(
            0_isize,
            successors,
            |&n| (5 - n).unsigned_abs(),
            |&n| n == 5,
        )
        .unwrap();

        assert_eq!(path.to_vec(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(path.cost(), 5);
        assert_eq!(expanded, 5);
    }

    #[test]
    fn shortest_path_with_heuristic_returns_none_when_unreachable() {
        let successors = |&node: &char| match node {
            'A' => vec![('B', 1)],
            _ => vec![],
        };

        assert!(shortest_path_with_heuristic('A', successors, |_| 0, |&n| n == 'Z').is_none());
    }
}
