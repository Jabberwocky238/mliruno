use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.mul",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceMulOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceMulOp {}

impl crate::IRPrint for VectorReduceMulOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
