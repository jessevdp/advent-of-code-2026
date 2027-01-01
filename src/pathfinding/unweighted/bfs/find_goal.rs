use std::collections::VecDeque;
use std::hash::Hash;

use crate::pathfinding::search_tree::{NodeId, SearchTree};

pub(in crate::pathfinding::unweighted) fn find_goal<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<(SearchTree<N>, NodeId)>
where
    N: Eq + Hash,
    IN: IntoIterator<Item = N>,
{
    let (mut tree, start_id) = SearchTree::with_start(start);
    let mut open = VecDeque::from([start_id]);

    while let Some(id) = open.pop_front() {
        if is_goal(tree.node(id)) {
            return Some((tree, id));
        }

        let next_cost = tree.cost(id) + 1;
        for next_node in successors(tree.node(id)) {
            if let Some(next_id) = tree.relax(next_node, next_cost, id) {
                open.push_back(next_id);
            }
        }
    }

    None
}
