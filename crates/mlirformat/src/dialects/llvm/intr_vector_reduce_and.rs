use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.and",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceAndOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
