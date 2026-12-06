use super::*;

#[mlir::op(
    "transform.match.structured.body",
    format = "$operand_handle attr-dict `:` type($operand_handle)",
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredBodyOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub reduction_position: Option<Attribute<'static>>,
    #[attr]
    pub passthrough: bool,
    #[attr]
    pub elementwise: bool,
    pub contraction: Option<Attribute<'static>>,
    pub operand_handle_ty: Type<'static>,
}
