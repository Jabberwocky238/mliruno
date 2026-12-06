use super::*;

#[mlir::op(
    "transform.match.structured.num_inits",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredNumInitsOp {
    pub operand_handle: ValueId,
    pub result: Type<'static>,
}
