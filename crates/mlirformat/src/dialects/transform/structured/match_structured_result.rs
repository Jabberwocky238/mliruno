use super::*;

#[mlir::op(
    "transform.match.structured.result",
    format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type(operands, results)",
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredResultOp {
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attribute<'static>,
    #[attr]
    pub any: bool,
    #[attr]
    pub single: bool,
    pub result: Type<'static>,
}
