#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector multi_reduction-like operations should be
/// transformed such that all reduction dimensions become innermost or
/// outermost, depending on `lowering_strategy`.
///
/// This populates the patterns from
/// `populateVectorMultiReductionReorderPatterns`, i.e.:
/// * `InnerOuterDimReductionConversion`
#[mlir::op("transform.apply_patterns.vector.reorder_multi_reduction_dims", format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict")]
pub struct ApplyReorderMultiReductionPatternsOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub lowering_strategy: Option<VectorMultiReductionLowering>,
}
