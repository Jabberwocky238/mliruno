use super::*;

#[mlir::op(
    "arith.minsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MinSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
