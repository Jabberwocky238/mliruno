use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umax",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
