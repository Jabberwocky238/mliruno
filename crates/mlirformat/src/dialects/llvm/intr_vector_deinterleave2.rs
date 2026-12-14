use super::*;

#[mlir::op(
    "llvm.intr.vector.deinterleave2",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyVector(vec), LLVM_Type(res))
)]
pub struct VectorDeinterleave2Op {
    pub vec: ValueId,
    pub res: Type<'static>,
}
