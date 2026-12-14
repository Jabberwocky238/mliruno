use super::*;

#[mlir::op(
    "llvm.intr.is.fpclass",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(in_), LLVM_Type(res), I32Attr(bit))
)]
pub struct IsFPClass {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i32")]
    pub bit: Attribute<'static>,
    pub res: Type<'static>,
}
