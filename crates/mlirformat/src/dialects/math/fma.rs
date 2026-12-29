use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "math.fma",
    format = "$a `,` $b `,` $c ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct FmaOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub roundingmode: Option<crate::dialects::arith::RoundingMode>,
    pub result: Ty,
}
