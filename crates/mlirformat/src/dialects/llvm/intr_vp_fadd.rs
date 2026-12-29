use super::*;

#[mlir::op(
    "llvm.intr.vp.fadd",
    traits(Pure, LLVM_VectorOf<AnyFloat>(lhs), LLVM_VectorOf<AnyFloat>(rhs), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPFAddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPFAddOp {}

impl crate::IRPrint for VPFAddOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
