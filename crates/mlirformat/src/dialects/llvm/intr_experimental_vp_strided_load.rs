use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.load",
    generic_only,
    traits(LLVM_AnyPointer(ptr), AnySignlessInteger(stride), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPStridedLoadOp {
    pub ptr: ValueId,
    pub stride: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
