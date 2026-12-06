use super::*;

#[mlir::op(
    "transform.match.operation_name",
    format = "$operand_handle $op_names attr-dict `:` type($operand_handle)",
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchOperationNameOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub op_names: Attribute<'static>,
    pub operand_handle_ty: Type<'static>,
}
