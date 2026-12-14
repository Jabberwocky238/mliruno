use super::*;

#[mlir::op(
    "transform.match.structured.num_inits",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(result))
)]
pub struct MatchStructuredNumInitsOp {
    pub operand_handle: ValueId,
    pub result: Type<'static>,
}
