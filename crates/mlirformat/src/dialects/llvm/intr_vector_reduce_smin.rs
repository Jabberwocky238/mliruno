use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smin",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceSMinOp {}

impl crate::IRPrint for VectorReduceSMinOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
