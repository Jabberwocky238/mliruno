use super::*;

#[mlir::op(
    "llvm.insertvalue",
    format = "$value `,` $container `` $position attr-dict `:` type($container) custom<InsertExtractValueElementType>(type($value), ref(type($container)), ref($position))",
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
    #[dtype(field = res)]
    pub value_ty: Type<'static>,
    pub res: Type<'static>,
}
