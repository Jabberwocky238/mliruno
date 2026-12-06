use super::*;

#[mlir::op(
    "transform.match.structured.num_inits",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredNumInitsOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
    pub result: Type<'static>,
}
