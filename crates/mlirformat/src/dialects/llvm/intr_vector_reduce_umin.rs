use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umin",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
