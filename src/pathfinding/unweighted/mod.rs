use std::hash::Hash;

mod bfs;
mod builder;

pub use builder::Unweighted;

pub fn unweighted<N, S, IN>(start: N, successors: S) -> Unweighted<N, S>
where
    N: Eq + Hash,
    S: FnMut(&N) -> IN,
    IN: IntoIterator<Item = N>,
{
    Unweighted::new(start, successors)
}
