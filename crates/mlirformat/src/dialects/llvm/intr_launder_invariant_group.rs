use super::*;

#[mlir::op(
    "llvm.intr.launder.invariant.group",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(SameOperandsAndResultType)
)]
pub struct LaunderInvariantGroupOp {
    pub ptr: ValueId,
    pub res: Type<'static>,
}
