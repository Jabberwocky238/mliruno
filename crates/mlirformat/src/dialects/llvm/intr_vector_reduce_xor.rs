use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.xor",
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceXorOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorReduceXorOp {}

impl crate::IRPrint for VectorReduceXorOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
