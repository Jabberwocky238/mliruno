use super::*;

#[mlir::op(
    "transform.apply_patterns.scf.for_loop_canonicalization",
    format = "attr-dict"
)]
pub struct ApplyForLoopCanonicalizationPatternsOp {

}
