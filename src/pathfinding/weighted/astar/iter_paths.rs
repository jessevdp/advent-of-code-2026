use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::hash::{Hash, Hasher};

use rustc_hash::FxHashMap;

use crate::pathfinding::Path;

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
    let mut open = BinaryHeap::from([Entry {
        estimated_total: heuristic(start_path.end()),
        path: start_path,
    }]);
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
                open.push(Entry {
                    estimated_total: new_cost + heuristic(path.end()),
                    path: path.clone(),
                });
                best_costs.insert(PathKey(path), new_cost);
            }
        }

        while let Some(entry) = open.pop() {
            if entry.path.cost() > best_costs[entry.path.end()] {
                continue;
            } else {
                pending = Some(entry.path.clone());
                return Some(entry.path);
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

struct Entry<N> {
    estimated_total: usize,
    path: Path<N>,
}

impl<N> PartialEq for Entry<N> {
    fn eq(&self, other: &Self) -> bool {
        self.estimated_total == other.estimated_total && self.path.cost() == other.path.cost()
    }
}

impl<N> Eq for Entry<N> {}

impl<N> PartialOrd for Entry<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<N> Ord for Entry<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimated_total
            .cmp(&self.estimated_total)
            .then_with(|| self.path.cost().cmp(&other.path.cost()))
    }
}
