use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smax",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
