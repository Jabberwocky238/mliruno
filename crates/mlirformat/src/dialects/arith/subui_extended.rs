use super::*;

#[mlir::op(
    "arith.subui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($diff) `,` type($borrow)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, rhs, diff))
)]
pub struct SubUIExtended {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub diff: Type<'static>,
    pub borrow: Type<'static>,
}
