use super::*;

#[mlir::op(
    "llvm.intr.vp.select", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPSelectMinOp {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(true_val_ty)]
    pub true_val: ValueId,
    #[slot(false_val_ty)]
    pub false_val: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub cond_ty: Type<'static>,
    pub true_val_ty: Type<'static>,
    pub false_val_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
