//! llvm 方言专属的 pass：中端优化（SPEC 12.3）

mod sroa;

pub use sroa::ScalarReplacementOfAggregates;
