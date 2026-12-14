use super::*;

#[mlir::op(
    "transform.num_associations",
    format = "$handle attr-dict `:` functional-type(operands, results)",
    traits(ParamProducerTransformOpTrait, TransformParamTypeInterface(num))
)]
pub struct NumAssociationsOp {
    pub handle: ValueId,
    pub num: Type<'static>,
}
