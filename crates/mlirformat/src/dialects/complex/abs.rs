use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.abs",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct AbsOp {
    pub complex: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    #[dtype(map(complex, part_type))]
    pub result: Ty,
}
