use super::*;

#[mlir::op(
    "arith.subf",
    format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct SubF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub roundingmode: Option<RoundingMode>,
    pub result: Ty,
}
