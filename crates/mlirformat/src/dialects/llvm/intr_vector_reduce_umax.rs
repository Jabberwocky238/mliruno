use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umax",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceUMaxOp {}

impl crate::IRPrint for VectorReduceUMaxOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
