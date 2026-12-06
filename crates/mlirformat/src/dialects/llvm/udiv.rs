use super::*;

#[mlir::op(
    "llvm.udiv",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    traits(ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct UDivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(name = "isExact")]
    pub is_exact: bool,
    pub res: Type<'static>,
}
