use super::*;

#[mlir::op(
    "llvm.intr.experimental.vp.strided.store", generic_only
)]
pub struct VPStridedStoreOp {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub val_ty: Type<'static>,
    pub ptr_ty: Type<'static>,
    pub stride_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
}
