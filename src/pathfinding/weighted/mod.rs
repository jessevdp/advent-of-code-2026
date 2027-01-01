use std::hash::Hash;

mod astar;
mod builder;

pub use builder::{Weighted, WeightedWithHeuristic};

pub fn weighted<N, S, IN>(start: N, successors: S) -> Weighted<N, S>
where
    N: Eq + Hash,
    S: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, usize)>,
{
    Weighted::new(start, successors)
}
