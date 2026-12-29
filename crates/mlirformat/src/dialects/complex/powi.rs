use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.powi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result) `,` type($rhs)",
    traits(Pure, Elementwise, SameOperandsAndResultShape, AllTypesMatch(lhs, result))
)]
pub struct PowiOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
