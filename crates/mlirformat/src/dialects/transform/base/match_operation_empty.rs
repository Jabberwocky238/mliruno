use super::*;

#[mlir::op(
    "transform.match.operation_empty",
    format = "$operand_handle attr-dict `:` type($operand_handle)",
    traits(TransformOpInterface, AtMostOneOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle))
)]
pub struct MatchOperationEmptyOp {
    pub operand_handle: ValueId,
}
