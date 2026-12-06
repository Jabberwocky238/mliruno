use super::*;

#[mlir::op(
    "llvm.intr.is.fpclass", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct IsFPClass {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i32")]
    pub bit: Attribute<'static>,
    pub in_ty: Type<'static>,
    pub res: Type<'static>,
}
