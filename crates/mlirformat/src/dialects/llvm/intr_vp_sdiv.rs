use super::*;

#[mlir::op(
    "llvm.intr.vp.sdiv",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(lhs), LLVM_VectorOf<AnySignlessInteger>(rhs), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPSDivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPSDivOp {}

impl crate::IRPrint for VPSDivOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
