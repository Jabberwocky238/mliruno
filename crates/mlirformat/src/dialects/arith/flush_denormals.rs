use super::*;

#[mlir::op(
    "arith.flush_denormals",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(operand, result), Elementwise)
)]
pub struct FlushDenormals {
    pub operand: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
