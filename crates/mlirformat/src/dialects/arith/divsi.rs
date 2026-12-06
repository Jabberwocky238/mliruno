use super::*;

#[mlir::op(
    "arith.divsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    results(result),
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct DivSI {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'static>,
}
