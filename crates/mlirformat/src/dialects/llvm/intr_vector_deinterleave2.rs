use super::*;

#[mlir::op(
    "llvm.intr.vector.deinterleave2",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VectorDeinterleave2Op {
    pub vec: ValueId,
    pub res: Type<'static>,
}
