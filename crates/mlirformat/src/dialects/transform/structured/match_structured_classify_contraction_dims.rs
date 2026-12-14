use super::*;

#[mlir::op(
    "transform.match.structured.classify_contraction_dims",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(batch), TransformParamTypeInterface(m), TransformParamTypeInterface(n), TransformParamTypeInterface(k))
)]
pub struct MatchStructuredClassifyContractionDimsOp {
    pub operand_handle: ValueId,
    pub batch: Type<'static>,
    pub m: Type<'static>,
    pub n: Type<'static>,
    pub k: Type<'static>,
}
