use super::*;

#[mlir::op(
    "llvm.intr.ssa.copy",
    format = "$operand attr-dict `:` type($operand)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct SSACopyOp {
    pub operand: ValueId,
    pub res: Ty,
}
