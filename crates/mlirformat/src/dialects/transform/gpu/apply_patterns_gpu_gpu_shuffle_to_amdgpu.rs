use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu",
    format = "(`chipset` `=` $chipset^)? attr-dict",
    traits(StrAttr(chipset))
)]
pub struct ApplyGPUPromoteShuffleToAMDGPUPatternsOp {
    pub chipset: Option<Attr>,
}
