use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.mul",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_mul {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
