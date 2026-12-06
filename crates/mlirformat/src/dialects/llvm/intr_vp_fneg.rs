use super::*;

#[mlir::op(
    "llvm.intr.vp.fneg", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPFNegOp {
    #[slot(op_ty)]
    pub op: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub op_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
