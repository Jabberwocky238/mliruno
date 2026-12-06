use super::*;

#[mlir::op(
    "llvm.intr.strip.invariant.group",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(SameOperandsAndResultType)
)]
pub struct StripInvariantGroupOp {
    pub ptr: ValueId,
    pub res: Type<'static>,
}
