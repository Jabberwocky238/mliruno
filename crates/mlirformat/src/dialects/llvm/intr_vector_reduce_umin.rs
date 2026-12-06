use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umin", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_umin {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub in_ty: Type<'static>,
    pub res: Type<'static>,
}
