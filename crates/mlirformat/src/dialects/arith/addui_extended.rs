use super::*;

#[mlir::op(
    "arith.addui_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)",
    results(
        sum,
        overflow
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct AddUIExtended {
    #[slot(sum)]
    pub lhs: ValueId,
    #[slot(sum)]
    pub rhs: ValueId,
    pub sum: Type<'static>,
    pub overflow: Type<'static>,
}
