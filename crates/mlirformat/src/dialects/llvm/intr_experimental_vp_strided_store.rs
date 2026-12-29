use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.store",
    traits(LLVM_AnyVector(val), LLVM_AnyPointer(ptr), AnySignlessInteger(stride), LLVM_VectorOf<I1>(mask), I32(evl))
)]
pub struct VPStridedStoreOp {
    pub val: ValueId,
    pub ptr: ValueId,
    pub stride: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPStridedStoreOp {}

impl crate::IRPrint for VPStridedStoreOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
