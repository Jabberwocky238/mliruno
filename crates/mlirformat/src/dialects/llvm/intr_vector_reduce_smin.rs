use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smin",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
