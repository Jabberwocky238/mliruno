#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.create_mask and vector.constant_mask operations
/// should be lowered to finer-grained vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.lower_masks", format = "attr-dict")]
pub struct ApplyLowerMasksPatternsOp<'a> {
}
