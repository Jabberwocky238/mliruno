use super::*;

#[mlir::op(
    "llvm.intr.vector.deinterleave2", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct vector_deinterleave2 {
    #[slot(vec_ty)]
    pub vec: ValueId,
    pub vec_ty: Type<'static>,
    pub res: Type<'static>,
}
