use super::*;

#[mlir::op(
    "llvm.intr.usub.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct USubWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for USubWithOverflowOp {}

impl crate::IRPrint for USubWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
