use super::*;

#[mlir::op(
    "llvm.extractvalue",
    format = "$container `` $position attr-dict `:` type($container) custom<InsertExtractValueElementType>(type($res), ref(type($container)), ref($position))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractValueOp {
    #[slot(container_ty)]
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub container_ty: Type<'static>,
    #[dtype(field = container_ty)]
    pub res: Type<'static>,
}
