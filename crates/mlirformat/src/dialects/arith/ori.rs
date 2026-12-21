use super::*;

#[mlir::op(
    "arith.ori",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Pure, IsCommutative, IsIdempotent, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct OrI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
