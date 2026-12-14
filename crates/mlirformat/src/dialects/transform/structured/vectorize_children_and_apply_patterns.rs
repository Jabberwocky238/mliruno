use super::*;

#[mlir::op(
    "transform.structured.vectorize_children_and_apply_patterns",
    format = "$target attr-dict `:`functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct VectorizeChildrenAndApplyPatternsOp {
    pub target: ValueId,
    pub fold_type_extensions_into_contract: bool,
    pub vectorize_padding: bool,
    pub vectorize_nd_extract: bool,
    pub flatten_1d_depthwise_conv: bool,
    pub disable_multi_reduction_to_contract_patterns: bool,
    pub disable_transfer_permutation_map_lowering_patterns: bool,
    pub transformed: Type<'static>,
}
