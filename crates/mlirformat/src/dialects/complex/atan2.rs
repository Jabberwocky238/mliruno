use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.atan2",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType)
)]
pub struct Atan2Op {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
