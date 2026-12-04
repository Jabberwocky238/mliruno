#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.prefetch.descriptor`: Prefetch given `nvgpu.tensormap.descriptor`
///
/// The Op brings the cache line containing the given `$tmaDescriptor` for
/// subsequent use by the `tma.async.load` instruction.
#[mlir::op("nvgpu.tma.prefetch.descriptor", format = "$tensorMapDescriptor (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor)")]
pub struct TmaPrefetchOp<'a> {
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
