use super::*;

#[mlir::op(
    "llvm.intr.umul.with.overflow",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsElementType)
)]
pub struct UMulWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Type<'static>,
}
