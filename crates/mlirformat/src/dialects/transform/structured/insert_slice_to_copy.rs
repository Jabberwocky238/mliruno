use super::*;

#[mlir::op(
    "transform.structured.insert_slice_to_copy",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct InsertSliceToCopyOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
