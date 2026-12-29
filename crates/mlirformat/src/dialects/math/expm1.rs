use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.expm1",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ExpM1Op {
    pub operand: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
