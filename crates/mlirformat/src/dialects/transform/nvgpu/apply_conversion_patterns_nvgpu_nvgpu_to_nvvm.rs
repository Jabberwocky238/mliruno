use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.nvgpu.nvgpu_to_nvvm",
    format = "attr-dict"
)]
pub struct ApplyNVGPUToNVVMConversionPatternsOp {

}
