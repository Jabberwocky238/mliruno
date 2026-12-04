#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert GPU dialect ops to NVVM dialect ops. These
/// patterns require an "LLVMTypeConverter".
#[mlir::op("transform.apply_conversion_patterns.gpu.gpu_to_nvvm", format = "attr-dict")]
pub struct ApplyGPUToNVVMConversionPatternsOp<'a> {
    #[attr(int = "i16", default = "1")]
    pub benefit: Option<Attribute<'a>>,
}
