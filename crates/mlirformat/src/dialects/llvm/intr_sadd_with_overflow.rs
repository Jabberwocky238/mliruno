use super::*;

#[mlir::op(
    "llvm.intr.sadd.with.overflow",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsElementType)
)]
pub struct SAddWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Type<'static>,
}
