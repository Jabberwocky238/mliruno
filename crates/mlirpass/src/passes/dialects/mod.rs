//! 方言专属的 pass（SPEC 7.2：`passes/dialects/<方言>/`）

mod llvm;

pub use llvm::{GlobalValueNumbering, InstCombine, ScalarReplacementOfAggregates};
