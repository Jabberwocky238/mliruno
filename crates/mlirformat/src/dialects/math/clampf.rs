use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.clampf",
    format = "$operand `to` ` ` `[` $min `,` $max `]` (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ClampFOp {
    pub operand: ValueId,
    pub min: ValueId,
    pub max: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
