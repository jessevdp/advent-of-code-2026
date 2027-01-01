use std::collections::BinaryHeap;
use std::hash::Hash;

use rustc_hash::FxHashMap;

use crate::pathfinding::Reached;

use super::entry::Entry;

pub(in crate::pathfinding::weighted) fn iter_costs<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
) -> impl Iterator<Item = Reached<N>>
where
    N: Eq + Hash + Clone,
    IN: IntoIterator<Item = (N, usize)>,
{
    let mut best_costs = FxHashMap::default();
    best_costs.insert(start.clone(), 0);
    let mut open = BinaryHeap::from([Entry::new(start, 0, 0)]);
    let mut pending: Option<Reached<N>> = None;

    std::iter::from_fn(move || {
        if let Some(current) = pending.take() {
            for (next_node, edge_cost) in successors(&current.node) {
                let new_cost = current.cost + edge_cost;

                if best_costs
                    .get(&next_node)
                    .is_some_and(|&best| new_cost >= best)
                {
                    continue;
                }

                best_costs.insert(next_node.clone(), new_cost);
                open.push(Entry::new(next_node, new_cost, 0));
            }
        }

        while let Some(entry) = open.pop() {
            if entry.cost > best_costs[&entry.item] {
                continue;
            }
            let reached = Reached {
                node: entry.item,
                cost: entry.cost,
            };
            pending = Some(reached.clone());
            return Some(reached);
        }

        None
    })
}
