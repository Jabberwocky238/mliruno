use super::*;

#[mlir::op(
    "llvm.freeze",
    format = "$val attr-dict `:` type($val)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct FreezeOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
