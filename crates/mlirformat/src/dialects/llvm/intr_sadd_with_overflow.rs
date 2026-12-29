use super::*;

#[mlir::op(
    "llvm.intr.sadd.with.overflow",
    traits(Pure, SameOperandsElementType)
)]
pub struct SAddWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for SAddWithOverflowOp {}

impl crate::IRPrint for SAddWithOverflowOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
