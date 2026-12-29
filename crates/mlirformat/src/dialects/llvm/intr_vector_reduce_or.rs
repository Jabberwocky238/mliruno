use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.or",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceOrOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceOrOp {}

impl crate::IRPrint for VectorReduceOrOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
