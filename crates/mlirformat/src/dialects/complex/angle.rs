use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "complex.angle",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(Pure, Elementwise)
)]
pub struct AngleOp {
    pub complex: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    #[dtype(map(complex, part_type))]
    pub result: Ty,
}
