//! llvm 方言专属的 pass：中端优化（SPEC 12.3）

mod gvn;
mod instcombine;
mod memory;
mod simplify_cfg;
mod sroa;

pub use gvn::GlobalValueNumbering;
pub use instcombine::InstCombine;
pub use sroa::ScalarReplacementOfAggregates;
