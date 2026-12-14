use super::*;

#[mlir::op(
    "transform.loop.pipeline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(transformed))
)]
pub struct LoopPipelineOp {
    pub target: ValueId,
    #[attr(int = "i64", default = "1")]
    pub iteration_interval: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "10")]
    pub read_latency: Option<Attribute<'static>>,
    pub transformed: Type<'static>,
}
