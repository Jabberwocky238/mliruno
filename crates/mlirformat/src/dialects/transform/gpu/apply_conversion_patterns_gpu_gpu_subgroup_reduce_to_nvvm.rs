use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm",
    format = "attr-dict"
)]
pub struct ApplyGPUSubgroupReduceToNVVMConversionPatternsOp {

}
