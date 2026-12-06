use super::*;

#[mlir::op(
    "transform.match.structured.num_inputs",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredNumInputsOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
    pub result: Type<'static>,
}
