use super::*;

#[mlir::op(
    "transform.structured.transpose_matmul",
    format = "$target (`<` $inputToTranspose^ `>`)? attr-dict `:` functional-type($target, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct TransposeMatmulOp {
    pub target: ValueId,
    #[name = "inputToTranspose"]
    #[attr(int = "i32", default = "lhs")]
    pub input_to_transpose: TransposeMatmulInput,
    pub transformed: Type<'static>,
}
