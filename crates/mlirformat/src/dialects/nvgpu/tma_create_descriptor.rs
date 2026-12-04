#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.create.descriptor`: TMA create descriptor
///
/// The Op creates a tensor map descriptor object representing tiled memory
/// region. To do that it calls CUDA Driver's `cuTensorMapEncodeTiled`. The
/// descriptor is used by Tensor Memory Access (TMA).
///
/// The `tensor` is the source tensor to be tiled.
///
/// The `boxDimensions` is the size of the tiled memory region in each dimension.
///
/// For more information see below:
/// https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__TENSOR__MEMORY.html
#[mlir::op("nvgpu.tma.create.descriptor", format = "$tensor `box` `[` $boxDimensions `]` attr-dict `:` type($tensor) `->` type($tensorMap)", results(tensor_map))]
pub struct TmaCreateDescriptorOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(box_dimensions_ty, name = "boxDimensions")]
    pub box_dimensions: Vec<ValueId>,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub box_dimensions_ty: Type<'a>,
    #[dtype(name = "tensorMap", strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map: Type<'a>,
}
