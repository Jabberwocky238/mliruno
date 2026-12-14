use super::*;

#[mlir::op(
    "transform.structured.transpose_matmul",
    format = "$target (`<` $inputToTranspose^ `>`)? attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct TransposeMatmulOp {
    pub target: ValueId,
    #[name = "inputToTranspose"]
    #[attr(default = "lhs")]
    pub input_to_transpose: TransposeMatmulInput,
    pub transformed: Type<'static>,
}
