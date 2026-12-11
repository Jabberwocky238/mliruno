use super::*;

#[mlir::op(
    "arith.andi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, IsIdempotent, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct AndI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
