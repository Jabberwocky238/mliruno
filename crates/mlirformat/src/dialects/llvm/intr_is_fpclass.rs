use super::*;

#[mlir::op(
    "llvm.intr.is.fpclass",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct IsFPClass {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i32")]
    pub bit: Attribute<'static>,
    pub res: Type<'static>,
}
