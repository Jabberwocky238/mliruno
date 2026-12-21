use super::*;

#[mlir::op(
    "arith.addui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)",
    traits(Pure, IsCommutative, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, rhs, sum), NonZeroSignlessIntegerOrIndexLike(lhs, rhs, sum), BoolLike(overflow), Elementwise)
)]
pub struct AddUIExtended {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub sum: Ty,
    pub overflow: Ty,
}
