use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.powf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct PowFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
