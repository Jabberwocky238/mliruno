use super::*;

#[mlir::op(
    "llvm.intr.vp.fmuladd", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPFMulAddOp {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[slot(op3_ty)]
    pub op3: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(evl_ty)]
    pub evl: ValueId,
    pub op1_ty: Type<'static>,
    pub op2_ty: Type<'static>,
    pub op3_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    #[dtype(is = i32)]
    pub evl_ty: Type<'static>,
    pub res: Type<'static>,
}
