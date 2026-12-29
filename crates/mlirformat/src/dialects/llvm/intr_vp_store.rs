use super::*;

#[mlir::op(
    "llvm.intr.vp.store",
    traits(LLVM_AnyVector(val), LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), I32(evl))
)]
pub struct VPStoreOp {
    pub val: ValueId,
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPStoreOp {}

impl crate::IRPrint for VPStoreOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
