use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.im",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct ImOp {
    pub complex: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    #[dtype(map(complex, part_type))]
    pub imaginary: Ty,
}
