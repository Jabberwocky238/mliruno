use super::*;

#[mlir::op(
    "llvm.extractvalue", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractValueOp {
    #[slot(container_ty)]
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub container_ty: Type<'static>,
    pub res: Type<'static>,
}
