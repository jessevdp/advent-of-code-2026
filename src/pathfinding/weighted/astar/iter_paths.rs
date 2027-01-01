use std::borrow::Borrow;
use std::collections::BinaryHeap;
use std::hash::{Hash, Hasher};

use rustc_hash::FxHashMap;

use crate::pathfinding::Path;

use super::entry::Entry;

pub(in crate::pathfinding::weighted) fn iter_paths<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
    mut heuristic: impl FnMut(&N) -> usize,
) -> impl Iterator<Item = Path<N>>
where
    N: Eq + Hash,
    IN: IntoIterator<Item = (N, usize)>,
{
    let start_path = Path::from_start(start);
    let mut best_costs = FxHashMap::default();
    best_costs.insert(PathKey(start_path.clone()), 0);
    let start_h = heuristic(start_path.end());
    let mut open = BinaryHeap::from([Entry::new(start_path, 0, start_h)]);
    let mut pending: Option<Path<N>> = None;

    std::iter::from_fn(move || {
        if let Some(current) = pending.take() {
            for (next_node, edge_cost) in successors(current.end()) {
                let new_cost = current.cost() + edge_cost;

                if best_costs
                    .get(&next_node)
                    .is_some_and(|&best| new_cost >= best)
                {
                    continue;
                }

                let path = current.extend(next_node, edge_cost);
                let h = heuristic(path.end());
                open.push(Entry::new(path.clone(), new_cost, h));
                best_costs.insert(PathKey(path), new_cost);
            }
        }

        while let Some(entry) = open.pop() {
            if entry.cost > best_costs[entry.item.end()] {
                continue;
            } else {
                pending = Some(entry.item.clone());
                return Some(entry.item);
            }
        }

        None
    })
}

struct PathKey<N>(Path<N>);

impl<N> Borrow<N> for PathKey<N> {
    fn borrow(&self) -> &N {
        self.0.end()
    }
}

impl<N: PartialEq> PartialEq for PathKey<N> {
    fn eq(&self, other: &Self) -> bool {
        self.0.end() == other.0.end()
    }
}

impl<N: Eq> Eq for PathKey<N> {}

impl<N: Hash> Hash for PathKey<N> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.end().hash(state);
    }
}
