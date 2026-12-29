use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.load",
    traits(LLVM_AnyPointer(ptr), AnySignlessInteger(stride), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPStridedLoadOp {
    pub ptr: ValueId,
    pub stride: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for VPStridedLoadOp {}

impl crate::IRPrint for VPStridedLoadOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
