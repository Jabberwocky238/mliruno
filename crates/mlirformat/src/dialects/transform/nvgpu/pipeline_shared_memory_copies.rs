use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.nvgpu.pipeline_shared_memory_copies",
    format = "`failures` `(` $failure_propagation_mode `)` $for_op attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(for_op), TransformHandleTypeInterface(result), I64Attr(depth))
)]
pub struct PipelineSharedMemoryCopiesOp {
    pub for_op: ValueId,
    #[attr(int = "i64")]
    pub depth: Attr,
    pub peel_epilogue: bool,
    #[attr(default = "suppress")]
    pub failure_propagation_mode: FailurePropagationMode,
    pub result: Ty,
}
