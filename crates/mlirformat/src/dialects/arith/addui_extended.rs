use super::*;

#[mlir::op(
    "arith.addui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, rhs, sum), NonZeroSignlessIntegerOrIndexLike(lhs, rhs, sum), BoolLike(overflow), Elementwise)
)]
pub struct AddUIExtended {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub sum: Type<'static>,
    pub overflow: Type<'static>,
}
