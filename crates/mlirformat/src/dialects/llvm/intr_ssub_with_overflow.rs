use super::*;

#[mlir::op(
    "llvm.intr.ssub.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct SSubWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for SSubWithOverflowOp {}

impl crate::IRPrint for SSubWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
