use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.reassociative_reshape_folding",
    format = "attr-dict"
)]
pub struct ApplyReassociativeReshapeFoldingPatternsOp {

}
