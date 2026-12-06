use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_wmma_to_nvvm",
    format = "attr-dict"
)]
pub struct ApplyGPUWwmaToNVVMConversionPatternsOp {

}
