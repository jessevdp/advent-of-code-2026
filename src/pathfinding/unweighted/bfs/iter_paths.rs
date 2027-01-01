use std::borrow::Borrow;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

use rustc_hash::FxHashSet;

use crate::pathfinding::Path;

pub(in crate::pathfinding::unweighted) fn iter_paths<N, IN>(
    start: N,
    mut successors: impl FnMut(&N) -> IN,
) -> impl Iterator<Item = Path<N>>
where
    N: Eq + Hash,
    IN: IntoIterator<Item = N>,
{
    let start_path = Path::from_start(start);
    let mut visited = FxHashSet::default();
    visited.insert(PathKey(start_path.clone()));
    let mut open = VecDeque::from([start_path]);
    let mut pending: Option<Path<N>> = None;

    std::iter::from_fn(move || {
        if let Some(current) = pending.take() {
            for next_node in successors(current.end()) {
                if visited.contains(&next_node) {
                    continue;
                }
                let path = current.extend(next_node, 1);
                visited.insert(PathKey(path.clone()));
                open.push_back(path);
            }
        }

        let next = open.pop_front()?;
        pending = Some(next.clone());
        Some(next)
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
