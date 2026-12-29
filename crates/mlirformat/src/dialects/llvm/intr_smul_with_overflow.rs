use super::*;

#[mlir::op(
    "llvm.intr.smul.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct SMulWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for SMulWithOverflowOp {}

impl crate::IRPrint for SMulWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
