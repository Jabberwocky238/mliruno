//! 通用变换（不属于某个方言）

mod cse;
mod dce;

pub use cse::CommonSubexpressionElimination;
pub use dce::DeadCodeElimination;
