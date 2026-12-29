use super::*;

#[mlir::op(
    "llvm.intr.uadd.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct UAddWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for UAddWithOverflowOp {}

impl crate::IRPrint for UAddWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
