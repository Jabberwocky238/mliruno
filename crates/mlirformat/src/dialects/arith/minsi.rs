use super::*;

#[mlir::op(
    "arith.minsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct MinSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
