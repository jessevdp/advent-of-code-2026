#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Required,
    Blocked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edges {
    pub top: Edge,
    pub bottom: Edge,
    pub left: Edge,
    pub right: Edge,
}
