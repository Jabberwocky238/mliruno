use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.store",
    generic_only
)]
pub struct VPStridedStoreOp {
    pub val: ValueId,
    pub ptr: ValueId,
    pub stride: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
}
