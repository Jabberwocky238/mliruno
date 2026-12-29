use super::*;

#[mlir::op(
    "llvm.intr.vp.fma",
    traits(Pure, LLVM_VectorOf<AnyFloat>(op1), LLVM_VectorOf<AnyFloat>(op2), LLVM_VectorOf<AnyFloat>(op3), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPFmaOp {
    pub op1: ValueId,
    pub op2: ValueId,
    pub op3: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPFmaOp {}

impl crate::IRPrint for VPFmaOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
