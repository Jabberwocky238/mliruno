use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.or",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_or {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
