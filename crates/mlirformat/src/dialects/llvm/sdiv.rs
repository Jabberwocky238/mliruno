use super::*;

#[mlir::op(
    "llvm.sdiv",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    traits(ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SDivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    pub is_exact: bool,
    pub res: Type<'static>,
}
