use super::*;

#[mlir::op(
    "transform.dlti.query",
    format = "$keys `at` $target attr-dict `:` functional-type(operands, results)",
    results(associated_attr),
    traits(TransformEachOpTrait)
)]
pub struct QueryOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub keys: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub associated_attr: Type<'static>,
}
