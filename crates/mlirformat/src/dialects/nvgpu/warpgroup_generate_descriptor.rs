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
    #[dtype(stripped = TensorMapDescriptorType)]
    pub tensor_map: ValueId,
    #[dtype(stripped = WarpgroupMatrixDescriptorType)]
    pub descriptor: Ty,
}
