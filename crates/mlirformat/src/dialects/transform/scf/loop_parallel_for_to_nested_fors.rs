use super::*;

#[mlir::op(
    "transform.loop.parallel_for_to_nested_fors",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct ParallelForToNestedForOps {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Vec<Type<'static>>,
}
