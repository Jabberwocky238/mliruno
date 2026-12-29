use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.sincos",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SincosOp {
    pub operand: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub sin: Ty,
    #[dtype(eq = sin)]
    pub cos: Ty,
}
