use super::*;

#[mlir::op(
    "llvm.intr.cttz", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct CountTrailingZerosOp {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'static>,
    pub res: Type<'static>,
}
