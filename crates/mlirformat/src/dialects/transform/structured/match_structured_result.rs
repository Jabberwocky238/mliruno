use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.match.structured.result",
    format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(operand_handle), MatchStructuredResult(any, single, result), I64Attr(position))
)]
pub struct MatchStructuredResultOp {
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attr,
    pub any: bool,
    pub single: bool,
    pub result: Ty,
}
