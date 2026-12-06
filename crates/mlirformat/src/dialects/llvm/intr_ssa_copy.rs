use super::*;

#[mlir::op(
    "llvm.intr.ssa.copy",
    format = "$operand attr-dict `:` type($operand)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SSACopyOp {
    #[slot(res)]
    pub operand: ValueId,
    pub res: Type<'static>,
}
