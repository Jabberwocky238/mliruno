use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.fpowi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs) `,` type($rhs)",
    traits(Pure, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, result))
)]
pub struct FPowIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
