use super::*;

#[mlir::op(
    "transform.match.structured.result",
    format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), MatchStructuredResult(any, single, result), I64Attr(position))
)]
pub struct MatchStructuredResultOp {
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attribute<'static>,
    pub any: bool,
    pub single: bool,
    pub result: Type<'static>,
}
