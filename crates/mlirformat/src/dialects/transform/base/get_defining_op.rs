use super::*;

#[mlir::op(
    "transform.get_defining_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(NavigationTransformOpTrait)
)]
pub struct GetDefiningOp {
    pub target: ValueId,
    pub result: Type<'static>,
}
