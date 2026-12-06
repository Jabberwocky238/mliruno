use super::*;

#[mlir::op(
    "transform.structured.transpose_matmul",
    format = "$target (`<` $inputToTranspose^ `>`)? attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct TransposeMatmulOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "inputToTranspose", int = "i32", default = "lhs")]
    pub input_to_transpose: TransposeMatmulInput,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
