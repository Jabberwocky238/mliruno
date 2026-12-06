use super::*;

#[mlir::op(
    "llvm.freeze",
    format = "$val attr-dict `:` type($val)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct FreezeOp {
    #[slot(res)]
    pub val: ValueId,
    pub res: Type<'static>,
}
