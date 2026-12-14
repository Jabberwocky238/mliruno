use super::*;

#[mlir::op(
    "transform.num_associations",
    format = "$handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, ParamProducerTransformOpTrait, TransformParamTypeInterface(num), NumAssociations(num))
)]
pub struct NumAssociationsOp {
    pub handle: ValueId,
    pub num: Type<'static>,
}
