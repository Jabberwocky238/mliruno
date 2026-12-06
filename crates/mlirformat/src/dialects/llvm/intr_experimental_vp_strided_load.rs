use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.load", generic_only,
    results(res)
)]
pub struct VPStridedLoadOp {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub ptr_ty: Type<'static>,
    pub stride_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
