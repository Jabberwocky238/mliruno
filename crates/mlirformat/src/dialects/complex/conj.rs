use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.conj",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise, SameOperandsAndResultType)
)]
pub struct ConjOp {
    pub complex: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
