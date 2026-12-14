use super::*;

#[mlir::op(
    "llvm.intr.abs",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<AnySignlessInteger>(in_), LLVM_Type(res))
)]
pub struct AbsOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attribute<'static>,
    pub res: Type<'static>,
}
