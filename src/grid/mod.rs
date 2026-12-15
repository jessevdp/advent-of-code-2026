#[allow(clippy::module_inception)]
mod grid;
mod slice;
mod view;

pub use grid::{Grid, Iter};
pub use slice::GridSlice;
pub use view::GridView;
