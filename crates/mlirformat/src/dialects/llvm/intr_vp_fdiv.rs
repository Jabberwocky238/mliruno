use super::*;

#[mlir::op(
    "llvm.intr.vp.fdiv",
    traits(Pure, LLVM_VectorOf<AnyFloat>(lhs), LLVM_VectorOf<AnyFloat>(rhs), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPFDivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPFDivOp {}

impl crate::IRPrint for VPFDivOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
