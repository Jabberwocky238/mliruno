use super::*;

#[mlir::op(
    "arith.shrsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct ShRSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    pub is_exact: bool,
    pub result: Ty,
}
