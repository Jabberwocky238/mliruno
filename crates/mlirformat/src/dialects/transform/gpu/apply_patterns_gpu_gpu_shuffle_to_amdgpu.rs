use super::*;

#[mlir::op(
    "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu",
    format = "(`chipset` `=` $chipset^)? attr-dict"
)]
pub struct ApplyGPUPromoteShuffleToAMDGPUPatternsOp {
    pub chipset: Option<Attribute<'static>>,
}
