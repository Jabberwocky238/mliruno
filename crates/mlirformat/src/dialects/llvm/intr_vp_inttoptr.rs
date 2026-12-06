use super::*;

#[mlir::op(
    "llvm.intr.vp.inttoptr", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPIntToPtrOp {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub src_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
