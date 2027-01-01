use std::collections::BinaryHeap;
use std::hash::Hash;

use crate::pathfinding::Path;
use crate::pathfinding::search_tree::SearchTree;

use super::entry::Entry;

pub(in crate::pathfinding::weighted) fn find_goal<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
    mut heuristic: impl FnMut(&N) -> usize,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<Path<N>>
where
    N: Eq + Hash,
    IN: IntoIterator<Item = (N, usize)>,
{
    let (mut tree, start_id) = SearchTree::with_start(start);
    let start_h = heuristic(tree.node(start_id));
    let mut open = BinaryHeap::from([Entry::new(start_id, 0, start_h)]);

    while let Some(entry) = open.pop() {
        let id = entry.item;

        if entry.cost > tree.cost(id) {
            continue;
        }

        if is_goal(tree.node(id)) {
            return Some(tree.into_path(id));
        }

        for (next_node, edge_cost) in successors(tree.node(id)) {
            let next_cost = entry.cost + edge_cost;
            if let Some(next_id) = tree.relax(next_node, next_cost, id) {
                let h = heuristic(tree.node(next_id));
                open.push(Entry::new(next_id, next_cost, h));
            }
        }
    }

    None
}
