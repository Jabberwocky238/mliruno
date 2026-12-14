use super::*;

#[mlir::op(
    "llvm.intr.vp.load",
    generic_only,
    traits(LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), I32(evl), LLVM_Type(res))
)]
pub struct VPLoadOp {
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
