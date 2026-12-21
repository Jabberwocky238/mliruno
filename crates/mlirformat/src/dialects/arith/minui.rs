use super::*;

#[mlir::op(
    "arith.minui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Pure, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct MinUI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
