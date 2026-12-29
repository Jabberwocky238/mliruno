use super::*;

#[mlir::op(
    "llvm.intr.vector.deinterleave2",
    traits(Pure, LLVM_AnyVector(vec), LLVM_Type(res))
)]
pub struct VectorDeinterleave2Op {
    pub vec: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VectorDeinterleave2Op {}

impl crate::IRPrint for VectorDeinterleave2Op {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
