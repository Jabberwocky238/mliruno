use super::*;

#[mlir::op(
    "arith.ori",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, IsIdempotent, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct OrI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
