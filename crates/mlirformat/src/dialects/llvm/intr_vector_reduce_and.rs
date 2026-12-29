use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.and",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceAndOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceAndOp {}

impl crate::IRPrint for VectorReduceAndOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
