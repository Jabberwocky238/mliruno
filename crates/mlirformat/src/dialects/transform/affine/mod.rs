//! affine 方言的变换 op（`transform.affine.*` 与 `transform.apply_patterns.affine.*` 等）

#[allow(unused_imports)]
use super::*;

mod simplify_bounded_affine_ops;
mod simplify_min_max_affine_ops;
mod super_vectorize;

pub use simplify_bounded_affine_ops::SimplifyBoundedAffineOpsOp;
pub use simplify_min_max_affine_ops::SimplifyMinMaxAffineOpsOp;
pub use super_vectorize::SuperVectorizeOp;
