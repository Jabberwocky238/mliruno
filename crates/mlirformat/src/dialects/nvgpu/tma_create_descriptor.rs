use super::*;

/// TMA create descriptor
#[mlir::op(
    "nvgpu.tma.create.descriptor",
    format = "$tensor `box` `[` $boxDimensions `]` attr-dict `:` type($tensor) `->` type($tensorMap)"
)]
pub struct TmaCreateDescriptorOp {
    pub tensor: ValueId,
    #[name = "boxDimensions"]
    #[dtype(is = index)]
    pub box_dimensions: Vec<ValueId>,
    #[name = "tensorMap"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map: Type<'static>,
}
