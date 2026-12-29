use super::*;

#[mlir::op(
    "llvm.intr.vp.fneg",
    traits(Pure, LLVM_VectorOf<AnyFloat>(op), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPFNegOp {
    pub op: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPFNegOp {}

impl crate::IRPrint for VPFNegOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
