use super::*;

#[mlir::op(
    "arith.maxui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MaxUI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
