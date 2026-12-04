#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to decompose linalg.pack and linalg.unpack into e.g.
/// tensor::PadOp, linalg::transposeOp Ops. Requires all outer dims to be unit.
#[mlir::op("transform.apply_patterns.linalg.decompose_pack_unpack", format = "attr-dict")]
pub struct ApplyDecomposeTensorPackUnpackPatternsOp<'a> {
}
