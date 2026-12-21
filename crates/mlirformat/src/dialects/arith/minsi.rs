use super::*;

#[mlir::op(
    "arith.minsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Pure, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct MinSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
