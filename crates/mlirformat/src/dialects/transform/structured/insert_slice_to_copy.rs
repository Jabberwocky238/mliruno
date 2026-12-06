use super::*;

#[mlir::op(
    "transform.structured.insert_slice_to_copy",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct InsertSliceToCopyOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
