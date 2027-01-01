#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached<N> {
    pub node: N,
    pub cost: usize,
}
