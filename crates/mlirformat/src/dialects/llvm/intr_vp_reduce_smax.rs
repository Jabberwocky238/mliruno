use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.smax", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPReduceSMaxOp {
    #[slot(satrt_value_ty)]
    pub satrt_value: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub satrt_value_ty: Type<'static>,
    pub val_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
