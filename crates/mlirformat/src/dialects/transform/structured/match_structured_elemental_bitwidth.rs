use super::*;

#[mlir::op(
    "transform.match.structured.elemental_bitwidth",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformValueHandleTypeInterface(operand_handle), TransformParamTypeInterface(result))
)]
pub struct MatchStructuredElementalBitwidthOp {
    pub operand_handle: ValueId,
    pub result: Type<'static>,
}
