use super::*;

#[mlir::op(
    "arith.subui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($diff) `,` type($borrow)",
    results(
        diff,
        borrow
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SubUIExtended {
    #[slot(diff)]
    pub lhs: ValueId,
    #[slot(diff)]
    pub rhs: ValueId,
    pub diff: Type<'static>,
    pub borrow: Type<'static>,
}
