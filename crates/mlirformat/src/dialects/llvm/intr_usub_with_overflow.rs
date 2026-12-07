use super::*;

#[mlir::op(
    "llvm.intr.usub.with.overflow",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsElementType)
)]
pub struct USubWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Type<'static>,
}
