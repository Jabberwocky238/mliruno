use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.add",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceAddOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceAddOp {}

impl crate::IRPrint for VectorReduceAddOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
