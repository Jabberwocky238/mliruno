//! llvm 方言专属的 pass：中端优化（SPEC 12.3）

mod instcombine;
mod sroa;

pub use instcombine::InstCombine;
pub use sroa::ScalarReplacementOfAggregates;
