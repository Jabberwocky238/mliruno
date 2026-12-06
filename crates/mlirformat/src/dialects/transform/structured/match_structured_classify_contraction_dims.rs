use super::*;

#[mlir::op(
    "transform.match.structured.classify_contraction_dims",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    results(batch, m, n, k),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredClassifyContractionDimsOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
    pub batch: Type<'static>,
    pub m: Type<'static>,
    pub n: Type<'static>,
    pub k: Type<'static>,
}
