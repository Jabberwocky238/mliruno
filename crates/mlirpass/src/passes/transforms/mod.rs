//! 通用变换（不属于某个方言）

mod canonicalize;
mod cse;
mod dce;

pub use canonicalize::Canonicalize;
pub use cse::CommonSubexpressionElimination;
pub use dce::DeadCodeElimination;
