use super::*;

#[mlir::op(
    "arith.mulsi_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, rhs, low), NonZeroSignlessIntegerOrIndexLike(lhs, rhs, low, high), Elementwise)
)]
pub struct MulSIExtended {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub low: Type<'static>,
    #[dtype(eq = low)]
    pub high: Type<'static>,
}
