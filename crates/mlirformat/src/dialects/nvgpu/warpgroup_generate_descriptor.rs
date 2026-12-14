use super::*;

/// Generate a warpgroup matrix descriptor
#[mlir::op(
    "nvgpu.warpgroup.generate.descriptor",
    format = "$tensor `,` $tensorMap attr-dict `:` type($tensor) `,` type($tensorMap) `->` type($descriptor)",
    traits(WarpgroupGenerateDescriptor(tensor_map), ReadsAny)
)]
pub struct WarpgroupGenerateDescriptorOp {
    pub tensor: ValueId,
    #[name = "tensorMap"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map: ValueId,
    #[dtype(stripped = "!nvgpu.warpgroup.descriptor")]
    pub descriptor: Type<'static>,
}
