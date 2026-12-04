#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.fence.descriptor`: Insert fence given `nvgpu.tensormap.descriptor`
///
/// The Op fences the given `$tmaDescriptor`. This is necessary if the tensor map
/// descriptor was modified from the host using cudaMemcpy. In this case, the
/// kernel needs a fence after which it is safe to use `tensor.map`.
#[mlir::op("nvgpu.tma.fence.descriptor", format = "$tensorMapDescriptor attr-dict `:` type($tensorMapDescriptor)")]
pub struct TmaFenceOp<'a> {
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
}
