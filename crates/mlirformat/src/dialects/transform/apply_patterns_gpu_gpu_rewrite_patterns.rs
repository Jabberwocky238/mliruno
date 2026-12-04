#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects GPU rewrite patterns comprising:
/// 1. GpuAllReduceRewrite patterns
/// 2. GpuGlobalIdRewriter patterns
/// 3. GpuShuffleRewriter patterns
#[mlir::op("transform.apply_patterns.gpu.gpu_rewrite_patterns", format = "attr-dict")]
pub struct ApplyGPURewritePatternsOp<'a> {
}
