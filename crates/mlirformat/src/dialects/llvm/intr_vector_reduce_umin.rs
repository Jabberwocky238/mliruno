use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umin",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_umin {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
