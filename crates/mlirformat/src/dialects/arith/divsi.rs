use super::*;

#[mlir::op(
    "arith.divsi",
    format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct DivSI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    #[attr]
    pub is_exact: bool,
    pub result: Type<'static>,
}
