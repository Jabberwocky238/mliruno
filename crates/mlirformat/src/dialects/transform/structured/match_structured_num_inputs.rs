use super::*;

#[mlir::op(
    "transform.match.structured.num_inputs",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(result))
)]
pub struct MatchStructuredNumInputsOp {
    pub operand_handle: ValueId,
    pub result: Type<'static>,
}
