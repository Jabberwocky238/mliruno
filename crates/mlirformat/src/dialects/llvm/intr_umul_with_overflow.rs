use super::*;

#[mlir::op(
    "llvm.intr.umul.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct UMulWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for UMulWithOverflowOp {}

impl crate::IRPrint for UMulWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
