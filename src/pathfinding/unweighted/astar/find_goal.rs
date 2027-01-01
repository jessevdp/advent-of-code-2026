use std::hash::Hash;

use crate::pathfinding::search_tree::{NodeId, SearchTree};

pub(in crate::pathfinding::unweighted) fn find_goal<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
    mut heuristic: impl FnMut(&N) -> usize,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<(SearchTree<N>, NodeId)>
where
    N: Eq + Hash,
    IN: IntoIterator<Item = N>,
{
    let (mut tree, start_id) = SearchTree::with_start(start);
    let start_h = heuristic(tree.node(start_id));
    let mut buckets: Vec<Vec<(NodeId, usize)>> = Vec::new();
    buckets.resize_with(start_h + 1, Vec::new);
    buckets[start_h].push((start_id, 0));
    let mut min_f = start_h;

    while min_f < buckets.len() {
        let Some((id, cost)) = buckets[min_f].pop() else {
            min_f += 1;
            continue;
        };

        if cost > tree.cost(id) {
            continue;
        }

        if is_goal(tree.node(id)) {
            return Some((tree, id));
        }

        let next_cost = cost + 1;
        for next_node in successors(tree.node(id)) {
            if let Some(next_id) = tree.relax(next_node, next_cost, id) {
                let f = next_cost + heuristic(tree.node(next_id));
                if f >= buckets.len() {
                    buckets.resize_with(f + 1, Vec::new);
                }
                buckets[f].push((next_id, next_cost));
                min_f = min_f.min(f);
            }
        }
    }

    None
}
