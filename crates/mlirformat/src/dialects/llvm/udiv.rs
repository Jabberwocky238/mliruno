use super::*;

#[mlir::op(
    "llvm.udiv",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct UDivOp {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub res: Type<'static>,
}
