#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert NVGPU dialect ops to NVVM dialect ops. These
/// patterns require an "LLVMTypeConverter".
#[mlir::op("transform.apply_conversion_patterns.nvgpu.nvgpu_to_nvvm", format = "attr-dict")]
pub struct ApplyNVGPUToNVVMConversionPatternsOp<'a> {
}
