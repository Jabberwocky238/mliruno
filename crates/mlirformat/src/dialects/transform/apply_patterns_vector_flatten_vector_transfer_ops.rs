#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to rewrite contiguous row-major vector.transfer_read or
/// vector.transfer_write operations to a 1D operation.
#[mlir::op("transform.apply_patterns.vector.flatten_vector_transfer_ops", format = "(`target_vector_bitwidth` `=` $target_vector_bitwidth^)? attr-dict")]
pub struct ApplyFlattenVectorTransferOpsPatternsOp<'a> {
    #[attr(int = "ui32", default = "4294967295")]
    pub target_vector_bitwidth: Option<Attribute<'a>>,
}
