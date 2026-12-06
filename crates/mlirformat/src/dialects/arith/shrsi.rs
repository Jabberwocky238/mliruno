use super::*;

#[mlir::op(
    "arith.shrsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ShRSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub result: Type<'static>,
}
