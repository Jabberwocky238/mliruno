use super::*;

#[mlir::op(
    "transform.match.structured.result",
    format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredResultOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attribute<'static>,
    #[attr]
    pub any: bool,
    #[attr]
    pub single: bool,
    pub operand_handle_ty: Type<'static>,
    pub result: Type<'static>,
}
