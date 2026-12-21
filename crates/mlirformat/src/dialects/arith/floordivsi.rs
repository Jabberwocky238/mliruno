use super::*;

#[mlir::op(
    "arith.floordivsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct FloorDivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
