use super::*;

#[mlir::op(
    "llvm.intr.cttz",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct CountTrailingZerosOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_zero_poison: Attribute<'static>,
    pub res: Type<'static>,
}
