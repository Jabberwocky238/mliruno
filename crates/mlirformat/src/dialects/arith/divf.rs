use super::*;

#[mlir::op(
    "arith.divf",
    format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct DivF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub roundingmode: Option<RoundingMode>,
    pub result: Ty,
}
