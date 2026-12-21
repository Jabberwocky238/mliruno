use super::*;

#[mlir::op(
    "llvm.intr.uadd.with.overflow",
    generic_only,
    traits(Pure, SameOperandsElementType)
)]
pub struct UAddWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}
