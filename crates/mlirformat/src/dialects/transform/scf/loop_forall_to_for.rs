use super::*;

#[mlir::op(
    "transform.loop.forall_to_for",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct ForallToForOp {
    pub target: ValueId,
    pub transformed: Vec<Type<'static>>,
}
