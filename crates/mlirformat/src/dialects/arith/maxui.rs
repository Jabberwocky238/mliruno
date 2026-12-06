use super::*;

#[mlir::op(
    "arith.maxui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MaxUI {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'static>,
}
