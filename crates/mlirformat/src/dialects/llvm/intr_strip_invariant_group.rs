use super::*;

#[mlir::op(
    "llvm.intr.strip.invariant.group",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    results(res),
    traits(SameOperandsAndResultType)
)]
pub struct StripInvariantGroupOp {
    #[slot(res)]
    pub ptr: ValueId,
    pub res: Type<'static>,
}
