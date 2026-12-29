use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smax",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceSMaxOp {}

impl crate::IRPrint for VectorReduceSMaxOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
