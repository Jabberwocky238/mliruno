use super::*;

#[mlir::op(
    "llvm.intr.vector.interleave2",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(vec1, vec2), NoMemoryEffect)
)]
pub struct VectorInterleave2Op {
    pub vec1: ValueId,
    pub vec2: ValueId,
    pub res: Type<'static>,
}
