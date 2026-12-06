use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.mul", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType)
)]
pub struct vector_reduce_mul {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub in_ty: Type<'static>,
    pub res: Type<'static>,
}
