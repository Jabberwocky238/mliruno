use super::*;

#[mlir::op(
    "llvm.intr.vp.store",
    generic_only,
    traits(LLVM_AnyVector(val), LLVM_AnyPointer(ptr), LLVM_VectorOf<I1>(mask), I32(evl))
)]
pub struct VPStoreOp {
    pub val: ValueId,
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
}
