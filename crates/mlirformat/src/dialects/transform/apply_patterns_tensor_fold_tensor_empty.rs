#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.extract_slice and reassociative reshapes should be
/// folded into tensor.empty.
///
/// If `fold_single_use_only` is set to "true", only tensor.empty that have a
/// single use are folded.
#[mlir::op("transform.apply_patterns.tensor.fold_tensor_empty", format = "attr-dict")]
pub struct ApplyFoldTensorEmptyPatternsOp<'a> {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attribute<'a>>,
}
