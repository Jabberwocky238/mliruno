#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that mask operations should be lowered to fine-grained arithemtic
/// operations.
///
/// This is usually the last step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.materialize_masks", format = "attr-dict")]
pub struct ApplyMaterializeMasksPatternsOp<'a> {
}
