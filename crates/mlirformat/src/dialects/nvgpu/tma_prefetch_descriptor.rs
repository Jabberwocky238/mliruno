use super::*;

/// Prefetch given `nvgpu.tensormap.descriptor`
#[mlir::op(
    "nvgpu.tma.prefetch.descriptor",
    format = "$tensorMapDescriptor (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor)"
)]
pub struct TmaPrefetchOp {
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor: ValueId,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
