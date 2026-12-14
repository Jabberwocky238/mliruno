use super::*;

/// Insert fence given `nvgpu.tensormap.descriptor`
#[mlir::op(
    "nvgpu.tma.fence.descriptor",
    format = "$tensorMapDescriptor attr-dict `:` type($tensorMapDescriptor)",
    traits(AnyTypeOf<NVGPU_TensorMapDescriptor>(tensor_map_descriptor))
)]
pub struct TmaFenceOp {
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor: ValueId,
}
