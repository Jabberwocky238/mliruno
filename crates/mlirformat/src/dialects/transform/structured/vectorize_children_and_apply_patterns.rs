use super::*;

#[mlir::op(
    "transform.structured.vectorize_children_and_apply_patterns",
    format = "$target attr-dict `:`functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct VectorizeChildrenAndApplyPatternsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub fold_type_extensions_into_contract: bool,
    #[attr]
    pub vectorize_padding: bool,
    #[attr]
    pub vectorize_nd_extract: bool,
    #[attr]
    pub flatten_1d_depthwise_conv: bool,
    #[attr]
    pub disable_multi_reduction_to_contract_patterns: bool,
    #[attr]
    pub disable_transfer_permutation_map_lowering_patterns: bool,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
