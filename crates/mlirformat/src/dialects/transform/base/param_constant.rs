use super::*;

#[mlir::op(
    "transform.param.constant",
    format = "$value attr-dict `->` type($param)",
    results(param),
    traits(ParamProducerTransformOpTrait)
)]
pub struct ParamConstantOp {
    pub value: Attribute<'static>,
    pub param: Type<'static>,
}
