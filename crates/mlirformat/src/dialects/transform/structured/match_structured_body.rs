use super::*;

#[mlir::op(
    "transform.match.structured.body",
    format = "$operand_handle attr-dict `:` type($operand_handle)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), MatchStructuredBody(reduction_position, passthrough, elementwise, contraction), I64Attr(reduction_position))
)]
pub struct MatchStructuredBodyOp {
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub reduction_position: Option<Attribute<'static>>,
    pub passthrough: bool,
    pub elementwise: bool,
    pub contraction: Option<Attribute<'static>>,
}
