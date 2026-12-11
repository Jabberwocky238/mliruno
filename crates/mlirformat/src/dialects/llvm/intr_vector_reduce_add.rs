use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.add",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceAddOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
