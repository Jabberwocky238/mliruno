use super::*;

#[mlir::op(
    "llvm.intr.smul.with.overflow",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsElementType)
)]
pub struct SMulWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Type<'static>,
}
