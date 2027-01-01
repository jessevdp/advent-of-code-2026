use std::collections::VecDeque;
use std::hash::Hash;

use rustc_hash::FxHashSet;

use crate::pathfinding::Reached;

pub(in crate::pathfinding::unweighted) fn iter_costs<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
) -> impl Iterator<Item = Reached<N>>
where
    N: Eq + Hash + Clone,
    IN: IntoIterator<Item = N>,
{
    let mut visited = FxHashSet::default();
    visited.insert(start.clone());
    let mut open = VecDeque::from([Reached {
        node: start,
        cost: 0,
    }]);
    let mut pending: Option<Reached<N>> = None;

    std::iter::from_fn(move || {
        if let Some(current) = pending.take() {
            let next_cost = current.cost + 1;
            for next_node in successors(&current.node) {
                if visited.insert(next_node.clone()) {
                    open.push_back(Reached {
                        node: next_node,
                        cost: next_cost,
                    });
                }
            }
        }

        let next = open.pop_front()?;
        pending = Some(next.clone());
        Some(next)
    })
}
