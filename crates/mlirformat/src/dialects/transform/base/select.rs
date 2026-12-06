use super::*;

#[mlir::op(
    "transform.select",
    format = "$op_name `in` $target attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(NavigationTransformOpTrait)
)]
pub struct SelectOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub op_name: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
