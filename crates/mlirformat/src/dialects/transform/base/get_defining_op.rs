use super::*;

#[mlir::op(
    "transform.get_defining_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(NavigationTransformOpTrait)
)]
pub struct GetDefiningOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
