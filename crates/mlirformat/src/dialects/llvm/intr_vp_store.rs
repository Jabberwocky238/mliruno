use super::*;

#[mlir::op(
    "llvm.intr.vp.store",
    generic_only
)]
pub struct VPStoreOp {
    pub val: ValueId,
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
}
