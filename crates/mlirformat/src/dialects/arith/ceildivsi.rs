use super::*;

#[mlir::op(
    "arith.ceildivsi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct CeilDivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
