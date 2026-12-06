use super::*;

#[mlir::op(
    "transform.nvgpu.pipeline_shared_memory_copies",
    format = "`failures` `(` $failure_propagation_mode `)` $for_op attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct PipelineSharedMemoryCopiesOp {
    pub for_op: ValueId,
    #[attr(int = "i64")]
    pub depth: Attribute<'static>,
    #[attr]
    pub peel_epilogue: bool,
    #[attr(int = "i32", default = "suppress")]
    pub failure_propagation_mode: FailurePropagationMode,
    pub result: Type<'static>,
}
