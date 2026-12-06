use super::*;

#[mlir::op(
    "llvm.intr.vp.store", generic_only
)]
pub struct VPStoreOp {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub val_ty: Type<'static>,
    pub ptr_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
}
