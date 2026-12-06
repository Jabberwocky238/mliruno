use super::*;

#[mlir::op(
    "llvm.intr.vector.interleave2", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct vector_interleave2 {
    #[slot(vec1_ty)]
    pub vec1: ValueId,
    #[slot(vec1_ty)]
    pub vec2: ValueId,
    pub vec1_ty: Type<'static>,
    pub res: Type<'static>,
}
