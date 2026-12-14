use super::*;

#[mlir::op(
    "transform.loop.pipeline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(transformed), I64Attr(iteration_interval), I64Attr(read_latency))
)]
pub struct LoopPipelineOp {
    pub target: ValueId,
    #[attr(int = "i64", default = "1")]
    pub iteration_interval: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "10")]
    pub read_latency: Option<Attribute<'static>>,
    pub transformed: Type<'static>,
}
