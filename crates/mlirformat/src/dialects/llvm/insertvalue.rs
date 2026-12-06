use super::*;

#[mlir::op(
    "llvm.insertvalue", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct InsertValueOp {
    #[slot(res)]
    pub container: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub value_ty: Type<'static>,
    pub res: Type<'static>,
}
