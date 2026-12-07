use super::*;

#[mlir::op(
    "llvm.intr.ssa.copy",
    format = "$operand attr-dict `:` type($operand)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SSACopyOp {
    pub operand: ValueId,
    pub res: Type<'static>,
}
