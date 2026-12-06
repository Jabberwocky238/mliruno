use super::*;

#[mlir::op(
    "transform.match.structured.elemental_bitwidth",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    results(result)
)]
pub struct MatchStructuredElementalBitwidthOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
    pub result: Type<'static>,
}
