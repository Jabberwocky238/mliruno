use super::*;

#[mlir::op(
    "llvm.insertvalue",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(container, res), NoMemoryEffect)
)]
pub struct InsertValueOp {
    pub container: ValueId,
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub res: Type<'static>,
}
