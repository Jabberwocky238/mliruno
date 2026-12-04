#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert GPU dialect ops related to wmma ops
/// to NVVM dialect ops.
/// These patterns require an "LLVMTypeConverter".
#[mlir::op("transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm", format = "attr-dict")]
pub struct ApplyGPUSubgroupReduceToNVVMConversionPatternsOp<'a> {
}
