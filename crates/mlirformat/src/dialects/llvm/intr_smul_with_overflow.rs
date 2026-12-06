use super::*;

#[mlir::op(
    "llvm.intr.smul.with.overflow", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsElementType)
)]
pub struct SMulWithOverflowOp {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'static>,
    pub operand1_ty: Type<'static>,
    pub res: Type<'static>,
}
