use super::*;

#[mlir::op(
    "arith.maxnumf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct MaxNumF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmath"]
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub result: Ty,
}
