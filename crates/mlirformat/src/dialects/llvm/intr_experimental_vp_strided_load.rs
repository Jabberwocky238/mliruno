use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.load",
    generic_only
)]
pub struct VPStridedLoadOp {
    pub ptr: ValueId,
    pub stride: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
