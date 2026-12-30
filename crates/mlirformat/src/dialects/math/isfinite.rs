use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.isfinite",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    traits(Pure, Elementwise, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IsFiniteOp {
    pub operand: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    #[dtype(map(operand, crate::Shaped::i1_like))]
    pub result: Ty,
}
