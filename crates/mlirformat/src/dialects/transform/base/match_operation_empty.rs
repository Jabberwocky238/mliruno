use super::*;

#[mlir::op(
    "transform.match.operation_empty",
    format = "$operand_handle attr-dict `:` type($operand_handle)",
    traits(AtMostOneOpMatcherOpTrait)
)]
pub struct MatchOperationEmptyOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
}
