use super::*;

#[mlir::op(
    "transform.param.constant",
    format = "$value attr-dict `->` type($param)",
    traits(TransformOpInterface, ParamProducerTransformOpTrait, TransformParamTypeInterface(param))
)]
pub struct ParamConstantOp {
    pub value: Attribute<'static>,
    pub param: Type<'static>,
}
