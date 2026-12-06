use super::*;

#[mlir::op(
    "llvm.intr.vp.umax", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPUMaxOp {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub lhs_ty: Type<'static>,
    pub rhs_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
