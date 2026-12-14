use super::*;

#[mlir::op(
    "transform.get_type",
    format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type(operands, results)",
    traits(TransformOpInterface, TransformValueHandleTypeInterface(value), TransformParamTypeInterface(type_param))
)]
pub struct GetTypeOp {
    pub value: ValueId,
    pub elemental: bool,
    pub type_param: Type<'static>,
}
