use super::*;

#[mlir::op(
    "transform.match.operation_name",
    format = "$operand_handle $op_names attr-dict `:` type($operand_handle)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle))
)]
pub struct MatchOperationNameOp {
    pub operand_handle: ValueId,
    pub op_names: Attribute<'static>,
}
