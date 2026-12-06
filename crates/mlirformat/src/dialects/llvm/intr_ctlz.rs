use super::*;

#[mlir::op(
    "llvm.intr.ctlz", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct CountLeadingZerosOp {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'static>,
    pub res: Type<'static>,
}
