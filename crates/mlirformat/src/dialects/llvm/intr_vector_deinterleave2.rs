use super::*;

#[mlir::op(
    "llvm.intr.vector.deinterleave2",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct vector_deinterleave2 {
    pub vec: ValueId,
    pub res: Type<'static>,
}
