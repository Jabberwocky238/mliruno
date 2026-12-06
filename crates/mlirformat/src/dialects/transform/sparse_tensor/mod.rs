//! sparse_tensor 方言的变换 op（`transform.sparse_tensor.*` 与 `transform.apply_patterns.sparse_tensor.*` 等）

#[allow(unused_imports)]
use super::*;

mod match_sparse_inout;

pub use match_sparse_inout::MatchSparseInOut;
