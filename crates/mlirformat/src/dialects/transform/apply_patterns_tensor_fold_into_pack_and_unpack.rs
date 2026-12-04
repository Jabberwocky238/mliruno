#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that operations like tensor.pad and tensor.extract_slice should
/// be folded into linalg.pack and linalg.unpack operations, respectively.
#[mlir::op("transform.apply_patterns.tensor.fold_into_pack_and_unpack", format = "attr-dict")]
pub struct ApplyFoldIntoPackAndUnpackPatternsOp<'a> {
}
