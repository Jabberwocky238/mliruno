use super::*;

#[mlir::op(
    "arith.divsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct DivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    pub is_exact: bool,
    pub result: Type<'static>,
}
