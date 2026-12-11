use super::*;

/// Insert fence given `nvgpu.tensormap.descriptor`
#[mlir::op(
    "nvgpu.tma.fence.descriptor",
    format = "$tensorMapDescriptor attr-dict `:` type($tensorMapDescriptor)"
)]
pub struct TmaFenceOp {
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor: ValueId,
}
