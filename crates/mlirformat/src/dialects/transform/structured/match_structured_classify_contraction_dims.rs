use super::*;

#[mlir::op(
    "transform.match.structured.classify_contraction_dims",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(batch), TransformParamTypeInterface(m), TransformParamTypeInterface(n), TransformParamTypeInterface(k))
)]
pub struct MatchStructuredClassifyContractionDimsOp {
    pub operand_handle: ValueId,
    pub batch: Ty,
    pub m: Ty,
    pub n: Ty,
    pub k: Ty,
}
