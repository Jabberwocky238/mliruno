use super::*;

#[mlir::op(
    "llvm.intr.vp.umin",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(lhs), LLVM_VectorOf<AnySignlessInteger>(rhs), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPUMinOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPUMinOp {}

impl crate::IRPrint for VPUMinOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
