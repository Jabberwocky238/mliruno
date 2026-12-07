use super::*;

#[mlir::op(
    "llvm.freeze",
    format = "$val attr-dict `:` type($val)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct FreezeOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
