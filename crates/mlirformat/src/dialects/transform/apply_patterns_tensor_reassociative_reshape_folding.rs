#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that reassociative reshapes (tensor.collapse_shape /
/// tensor.expand_shape) should be folded with inverse rank expansions / rank
/// reductions (via tensor.insert_slice / tensor.extract_slice).
#[mlir::op("transform.apply_patterns.tensor.reassociative_reshape_folding", format = "attr-dict")]
pub struct ApplyReassociativeReshapeFoldingPatternsOp<'a> {
}
