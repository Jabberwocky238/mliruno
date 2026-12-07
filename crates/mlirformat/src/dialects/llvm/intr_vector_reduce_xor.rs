use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.xor",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_xor {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
