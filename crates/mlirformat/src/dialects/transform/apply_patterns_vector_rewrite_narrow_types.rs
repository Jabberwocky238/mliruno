#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector narrow rewrite operations should be applied.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
///
/// Warning: these patterns currently only work for little endian targets.
#[mlir::op("transform.apply_patterns.vector.rewrite_narrow_types", format = "attr-dict")]
pub struct ApplyRewriteNarrowTypePatternsOp<'a> {
}
