use super::*;

/// Prefetch given `nvgpu.tensormap.descriptor`
#[mlir::op(
    "nvgpu.tma.prefetch.descriptor",
    format = "$tensorMapDescriptor (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor)",
    traits(AnyTypeOf<NVGPU_TensorMapDescriptor>(tensor_map_descriptor), I1(predicate))
)]
pub struct TmaPrefetchOp {
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = TensorMapDescriptorType)]
    pub tensor_map_descriptor: ValueId,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
