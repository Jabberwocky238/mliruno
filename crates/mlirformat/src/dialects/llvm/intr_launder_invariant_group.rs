use super::*;

#[mlir::op(
    "llvm.intr.launder.invariant.group",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    results(res),
    traits(SameOperandsAndResultType)
)]
pub struct LaunderInvariantGroupOp {
    #[slot(res)]
    pub ptr: ValueId,
    pub res: Type<'static>,
}
