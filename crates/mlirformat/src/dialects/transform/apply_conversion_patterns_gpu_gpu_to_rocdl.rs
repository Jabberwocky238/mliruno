#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert GPU dialect ops to ROCDL dialect ops. These
/// patterns require an "LLVMTypeConverter".
#[mlir::op("transform.apply_conversion_patterns.gpu.gpu_to_rocdl", format = "`chipset` `=` $chipset attr-dict")]
pub struct ApplyGPUToROCDLConversionPatternsOp<'a> {
    pub chipset: Attribute<'a>,
}
