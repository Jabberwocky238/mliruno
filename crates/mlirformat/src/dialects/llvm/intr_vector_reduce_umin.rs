use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umin",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceUMinOp {}

impl crate::IRPrint for VectorReduceUMinOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
