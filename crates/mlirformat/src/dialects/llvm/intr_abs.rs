use super::*;

#[mlir::op(
    "llvm.intr.abs", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct AbsOp {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attribute<'static>,
    pub in_ty: Type<'static>,
    pub res: Type<'static>,
}
