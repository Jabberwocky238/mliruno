use super::*;

#[mlir::op(
    "arith.andi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, IsIdempotent, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct AndI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
