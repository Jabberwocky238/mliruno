use super::*;

#[mlir::op(
    "llvm.intr.uadd.with.overflow",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsElementType)
)]
pub struct UAddWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Type<'static>,
}
