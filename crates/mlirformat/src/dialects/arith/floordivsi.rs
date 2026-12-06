use super::*;

#[mlir::op(
    "arith.floordivsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct FloorDivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
