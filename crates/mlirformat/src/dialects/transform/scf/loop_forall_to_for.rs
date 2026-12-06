use super::*;

#[mlir::op(
    "transform.loop.forall_to_for",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct ForallToForOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Vec<Type<'static>>,
}
