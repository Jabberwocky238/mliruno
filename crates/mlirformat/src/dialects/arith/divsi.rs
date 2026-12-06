use super::*;

#[mlir::op(
    "arith.divsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct DivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'static>,
}
