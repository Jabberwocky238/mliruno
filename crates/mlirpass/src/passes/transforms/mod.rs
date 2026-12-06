//! 通用变换（不属于某个方言）

mod canonicalize;
mod cse;
mod dce;
mod simplify_regions;
#[cfg(test)]
mod test_simplify_regions;

pub use canonicalize::Canonicalize;
pub use cse::CommonSubexpressionElimination;
pub use dce::DeadCodeElimination;
pub use simplify_regions::RegionSimplify;
