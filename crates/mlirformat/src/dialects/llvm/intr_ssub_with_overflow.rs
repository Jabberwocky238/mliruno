use super::*;

#[mlir::op(
    "llvm.intr.ssub.with.overflow",
    generic_only,
    traits(Pure, SameOperandsElementType)
)]
pub struct SSubWithOverflowOp {
    pub operand0: ValueId,
    pub operand1: ValueId,
    pub res: Ty,
}
