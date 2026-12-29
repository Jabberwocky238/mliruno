use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.loop.pipeline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(transformed), I64Attr(iteration_interval), I64Attr(read_latency))
)]
pub struct LoopPipelineOp {
    pub target: ValueId,
    #[attr(int = "i64", default = "1")]
    pub iteration_interval: Option<Attr>,
    #[attr(int = "i64", default = "10")]
    pub read_latency: Option<Attr>,
    pub transformed: Ty,
}
